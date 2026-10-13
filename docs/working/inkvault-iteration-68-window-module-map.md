# InkVault — item map of the `crates/app/src/ui/window/` module (iteration 68)

Generated from the parsed syntax tree, not by reading the file. Every line number
is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with
the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.

```text
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

<a id="how-to-read"></a>

## How to read this document

| Field | Meaning |
|---|---|
| **Lines** | first–last line of the item, attributes and doc comments included |
| **Len** | lines spanned (`end - start + 1`) — a big number is a big block, not necessarily big logic |
| **Vis** | `pub`, `pub(crate)`, `pub(super)`, `pub(in …)`; `—` is private |
| **Recv** | receiver: `&self`, `&mut self`, `self`; `—` is an associated or free function |
| **Br** | branch count: `if` + `match` arms + loops. The crude cyclomatic numerator |
| **Dep** | deepest nesting of block-introducing expressions (if/match/loop/closure/unsafe) |
| **Doc** | first line of the doc comment, or the `cfg`/`test`/`unsafe` markers |
| **Calls** | name-level call edges. No type resolution — see the caveat in the call-graph section |

Counts are syntactic. `Br` and `Dep` are measured over the body with `syn`'s visitor and
are not a claim about runtime cost; a function with a high `Br` is hard to test, one with a
high `Dep` is hard to read.

<a id="contents"></a>

## Contents

- [How to read this document](#how-to-read)
- [Files](#files)
- [Aggregate](#aggregate)
- [File 1 — `crates/app/src/ui/window/caption.rs`](#f0)
  - [Overview](#f0-overview)
  - [Summary by kind](#f0-summary)
  - [Line-range map (top level)](#f0-lines)
  - [Impls](#f0-impls)
  - [Traits](#f0-traits)
  - [Free functions](#f0-fns)
  - [Types](#f0-types)
  - [Struct fields and enum variants](#f0-members)
  - [Modules](#f0-mods)
  - [Constants, statics, type aliases](#f0-consts)
  - [Tests](#f0-tests)
  - [Function metrics](#f0-metrics)
  - [Call graph](#f0-graph)
  - [Extraction clusters](#f0-clusters)
  - [Documentation coverage](#f0-docs)
  - [Visibility surface](#f0-pub)
  - [Imports](#f0-imports)
  - [Unsafe, panics and unwraps](#f0-audit)
  - [Line budget](#f0-budget)
  - [Refactoring recommendations](#f0-recs)
  - [Index A–Z](#f0-index)
  - [How to regenerate](#f0-regen)
- [File 2 — `crates/app/src/ui/window/editor_page_math.rs`](#f1)
  - [Overview](#f1-overview)
  - [Summary by kind](#f1-summary)
  - [Line-range map (top level)](#f1-lines)
  - [Impls](#f1-impls)
  - [Traits](#f1-traits)
  - [Free functions](#f1-fns)
  - [Types](#f1-types)
  - [Struct fields and enum variants](#f1-members)
  - [Modules](#f1-mods)
  - [Constants, statics, type aliases](#f1-consts)
  - [Tests](#f1-tests)
  - [Function metrics](#f1-metrics)
  - [Call graph](#f1-graph)
  - [Extraction clusters](#f1-clusters)
  - [Documentation coverage](#f1-docs)
  - [Visibility surface](#f1-pub)
  - [Imports](#f1-imports)
  - [Unsafe, panics and unwraps](#f1-audit)
  - [Line budget](#f1-budget)
  - [Refactoring recommendations](#f1-recs)
  - [Index A–Z](#f1-index)
  - [How to regenerate](#f1-regen)
- [File 3 — `crates/app/src/ui/window/editor_render.rs`](#f2)
  - [Overview](#f2-overview)
  - [Summary by kind](#f2-summary)
  - [Line-range map (top level)](#f2-lines)
  - [Impls](#f2-impls)
  - [Traits](#f2-traits)
  - [Free functions](#f2-fns)
  - [Types](#f2-types)
  - [Struct fields and enum variants](#f2-members)
  - [Modules](#f2-mods)
  - [Constants, statics, type aliases](#f2-consts)
  - [Tests](#f2-tests)
  - [Function metrics](#f2-metrics)
  - [Call graph](#f2-graph)
  - [Extraction clusters](#f2-clusters)
  - [Documentation coverage](#f2-docs)
  - [Visibility surface](#f2-pub)
  - [Imports](#f2-imports)
  - [Unsafe, panics and unwraps](#f2-audit)
  - [Line budget](#f2-budget)
  - [Refactoring recommendations](#f2-recs)
  - [Index A–Z](#f2-index)
  - [How to regenerate](#f2-regen)
- [File 4 — `crates/app/src/ui/window/find_helpers.rs`](#f3)
  - [Overview](#f3-overview)
  - [Summary by kind](#f3-summary)
  - [Line-range map (top level)](#f3-lines)
  - [Impls](#f3-impls)
  - [Traits](#f3-traits)
  - [Free functions](#f3-fns)
  - [Types](#f3-types)
  - [Struct fields and enum variants](#f3-members)
  - [Modules](#f3-mods)
  - [Constants, statics, type aliases](#f3-consts)
  - [Tests](#f3-tests)
  - [Function metrics](#f3-metrics)
  - [Call graph](#f3-graph)
  - [Extraction clusters](#f3-clusters)
  - [Documentation coverage](#f3-docs)
  - [Visibility surface](#f3-pub)
  - [Imports](#f3-imports)
  - [Unsafe, panics and unwraps](#f3-audit)
  - [Line budget](#f3-budget)
  - [Refactoring recommendations](#f3-recs)
  - [Index A–Z](#f3-index)
  - [How to regenerate](#f3-regen)
- [File 5 — `crates/app/src/ui/window/fmt.rs`](#f4)
  - [Overview](#f4-overview)
  - [Summary by kind](#f4-summary)
  - [Line-range map (top level)](#f4-lines)
  - [Impls](#f4-impls)
  - [Traits](#f4-traits)
  - [Free functions](#f4-fns)
  - [Types](#f4-types)
  - [Struct fields and enum variants](#f4-members)
  - [Modules](#f4-mods)
  - [Constants, statics, type aliases](#f4-consts)
  - [Tests](#f4-tests)
  - [Function metrics](#f4-metrics)
  - [Call graph](#f4-graph)
  - [Extraction clusters](#f4-clusters)
  - [Documentation coverage](#f4-docs)
  - [Visibility surface](#f4-pub)
  - [Imports](#f4-imports)
  - [Unsafe, panics and unwraps](#f4-audit)
  - [Line budget](#f4-budget)
  - [Refactoring recommendations](#f4-recs)
  - [Index A–Z](#f4-index)
  - [How to regenerate](#f4-regen)
- [File 6 — `crates/app/src/ui/window/iteration27_rename_tests.rs`](#f5)
  - [Overview](#f5-overview)
  - [Summary by kind](#f5-summary)
  - [Line-range map (top level)](#f5-lines)
  - [Impls](#f5-impls)
  - [Traits](#f5-traits)
  - [Free functions](#f5-fns)
  - [Types](#f5-types)
  - [Struct fields and enum variants](#f5-members)
  - [Modules](#f5-mods)
  - [Constants, statics, type aliases](#f5-consts)
  - [Tests](#f5-tests)
  - [Function metrics](#f5-metrics)
  - [Call graph](#f5-graph)
  - [Extraction clusters](#f5-clusters)
  - [Documentation coverage](#f5-docs)
  - [Visibility surface](#f5-pub)
  - [Imports](#f5-imports)
  - [Unsafe, panics and unwraps](#f5-audit)
  - [Line budget](#f5-budget)
  - [Refactoring recommendations](#f5-recs)
  - [Index A–Z](#f5-index)
  - [How to regenerate](#f5-regen)
- [File 7 — `crates/app/src/ui/window/iteration33_table_layout_tests.rs`](#f6)
  - [Overview](#f6-overview)
  - [Summary by kind](#f6-summary)
  - [Line-range map (top level)](#f6-lines)
  - [Impls](#f6-impls)
  - [Traits](#f6-traits)
  - [Free functions](#f6-fns)
  - [Types](#f6-types)
  - [Struct fields and enum variants](#f6-members)
  - [Modules](#f6-mods)
  - [Constants, statics, type aliases](#f6-consts)
  - [Tests](#f6-tests)
  - [Function metrics](#f6-metrics)
  - [Call graph](#f6-graph)
  - [Extraction clusters](#f6-clusters)
  - [Documentation coverage](#f6-docs)
  - [Visibility surface](#f6-pub)
  - [Imports](#f6-imports)
  - [Unsafe, panics and unwraps](#f6-audit)
  - [Line budget](#f6-budget)
  - [Refactoring recommendations](#f6-recs)
  - [Index A–Z](#f6-index)
  - [How to regenerate](#f6-regen)
- [File 8 — `crates/app/src/ui/window/landing.rs`](#f7)
  - [Overview](#f7-overview)
  - [Summary by kind](#f7-summary)
  - [Line-range map (top level)](#f7-lines)
  - [Impls](#f7-impls)
  - [Traits](#f7-traits)
  - [Free functions](#f7-fns)
  - [Types](#f7-types)
  - [Struct fields and enum variants](#f7-members)
  - [Modules](#f7-mods)
  - [Constants, statics, type aliases](#f7-consts)
  - [Tests](#f7-tests)
  - [Function metrics](#f7-metrics)
  - [Call graph](#f7-graph)
  - [Extraction clusters](#f7-clusters)
  - [Documentation coverage](#f7-docs)
  - [Visibility surface](#f7-pub)
  - [Imports](#f7-imports)
  - [Unsafe, panics and unwraps](#f7-audit)
  - [Line budget](#f7-budget)
  - [Refactoring recommendations](#f7-recs)
  - [Index A–Z](#f7-index)
  - [How to regenerate](#f7-regen)
- [File 9 — `crates/app/src/ui/window/mod.rs`](#f8)
  - [Overview](#f8-overview)
  - [Summary by kind](#f8-summary)
  - [Line-range map (top level)](#f8-lines)
  - [Impls](#f8-impls)
  - [Traits](#f8-traits)
  - [Free functions](#f8-fns)
  - [Types](#f8-types)
  - [Struct fields and enum variants](#f8-members)
  - [Modules](#f8-mods)
  - [Constants, statics, type aliases](#f8-consts)
  - [Tests](#f8-tests)
  - [Function metrics](#f8-metrics)
  - [Call graph](#f8-graph)
  - [Extraction clusters](#f8-clusters)
  - [Documentation coverage](#f8-docs)
  - [Visibility surface](#f8-pub)
  - [Imports](#f8-imports)
  - [Unsafe, panics and unwraps](#f8-audit)
  - [Line budget](#f8-budget)
  - [Refactoring recommendations](#f8-recs)
  - [Index A–Z](#f8-index)
  - [How to regenerate](#f8-regen)
- [File 10 — `crates/app/src/ui/window/settings.rs`](#f9)
  - [Overview](#f9-overview)
  - [Summary by kind](#f9-summary)
  - [Line-range map (top level)](#f9-lines)
  - [Impls](#f9-impls)
  - [Traits](#f9-traits)
  - [Free functions](#f9-fns)
  - [Types](#f9-types)
  - [Struct fields and enum variants](#f9-members)
  - [Modules](#f9-mods)
  - [Constants, statics, type aliases](#f9-consts)
  - [Tests](#f9-tests)
  - [Function metrics](#f9-metrics)
  - [Call graph](#f9-graph)
  - [Extraction clusters](#f9-clusters)
  - [Documentation coverage](#f9-docs)
  - [Visibility surface](#f9-pub)
  - [Imports](#f9-imports)
  - [Unsafe, panics and unwraps](#f9-audit)
  - [Line budget](#f9-budget)
  - [Refactoring recommendations](#f9-recs)
  - [Index A–Z](#f9-index)
  - [How to regenerate](#f9-regen)
- [File 11 — `crates/app/src/ui/window/table_layout.rs`](#f10)
  - [Overview](#f10-overview)
  - [Summary by kind](#f10-summary)
  - [Line-range map (top level)](#f10-lines)
  - [Impls](#f10-impls)
  - [Traits](#f10-traits)
  - [Free functions](#f10-fns)
  - [Types](#f10-types)
  - [Struct fields and enum variants](#f10-members)
  - [Modules](#f10-mods)
  - [Constants, statics, type aliases](#f10-consts)
  - [Tests](#f10-tests)
  - [Function metrics](#f10-metrics)
  - [Call graph](#f10-graph)
  - [Extraction clusters](#f10-clusters)
  - [Documentation coverage](#f10-docs)
  - [Visibility surface](#f10-pub)
  - [Imports](#f10-imports)
  - [Unsafe, panics and unwraps](#f10-audit)
  - [Line budget](#f10-budget)
  - [Refactoring recommendations](#f10-recs)
  - [Index A–Z](#f10-index)
  - [How to regenerate](#f10-regen)
- [File 12 — `crates/app/src/ui/window/tests.rs`](#f11)
  - [Overview](#f11-overview)
  - [Summary by kind](#f11-summary)
  - [Line-range map (top level)](#f11-lines)
  - [Impls](#f11-impls)
  - [Traits](#f11-traits)
  - [Free functions](#f11-fns)
  - [Types](#f11-types)
  - [Struct fields and enum variants](#f11-members)
  - [Modules](#f11-mods)
  - [Constants, statics, type aliases](#f11-consts)
  - [Tests](#f11-tests)
  - [Function metrics](#f11-metrics)
  - [Call graph](#f11-graph)
  - [Extraction clusters](#f11-clusters)
  - [Documentation coverage](#f11-docs)
  - [Visibility surface](#f11-pub)
  - [Imports](#f11-imports)
  - [Unsafe, panics and unwraps](#f11-audit)
  - [Line budget](#f11-budget)
  - [Refactoring recommendations](#f11-recs)
  - [Index A–Z](#f11-index)
  - [How to regenerate](#f11-regen)

<a id="files"></a>

## Files

| File | Lines | Top items | Items | Fns | Tests | Non-private | Commit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `crates/app/src/ui/window/caption.rs` | 118 | 9 | 9 | 4 | 0 | 4 | `3c23268` (dirty) |
| `crates/app/src/ui/window/editor_page_math.rs` | 220 | 14 | 15 | 8 | 0 | 9 | `3c23268` (dirty) |
| `crates/app/src/ui/window/editor_render.rs` | 1368 | 11 | 11 | 6 | 0 | 6 | `3c23268` (dirty) |
| `crates/app/src/ui/window/find_helpers.rs` | 198 | 10 | 10 | 5 | 0 | 5 | `3c23268` (dirty) |
| `crates/app/src/ui/window/fmt.rs` | 127 | 12 | 13 | 7 | 0 | 7 | `3c23268` (dirty) |
| `crates/app/src/ui/window/iteration27_rename_tests.rs` | 451 | 23 | 23 | 21 | 21 | 0 | `3c23268` (dirty) |
| `crates/app/src/ui/window/iteration33_table_layout_tests.rs` | 164 | 9 | 9 | 8 | 6 | 0 | `3c23268` (dirty) |
| `crates/app/src/ui/window/landing.rs` | 678 | 9 | 23 | 14 | 0 | 4 | `3c23268` (dirty) |
| `crates/app/src/ui/window/mod.rs` | 34392 | 362 | 1083 | 832 | 3 | 6 | `3c23268` (dirty) |
| `crates/app/src/ui/window/settings.rs` | 2404 | 11 | 50 | 40 | 0 | 3 | `3c23268` (dirty) |
| `crates/app/src/ui/window/table_layout.rs` | 142 | 8 | 8 | 3 | 0 | 3 | `3c23268` (dirty) |
| `crates/app/src/ui/window/tests.rs` | 1738 | 69 | 76 | 71 | 57 | 0 | `3c23268` (dirty) |

<a id="aggregate"></a>

## Aggregate

| Kind | Count | Lines |
| --- | ---: | ---: |
| fn | 242 | 6549 |
| method | 777 | 32474 |
| struct | 60 | 935 |
| enum | 17 | 158 |
| type alias | 2 | 14 |
| impl | 16 | 31367 |
| trait impl | 9 | 1902 |
| const | 135 | 445 |
| mod | 11 | 14 |
| use | 27 | 171 |
| module attr | 34 | 34 |

<a id="f0"></a>

## File 1 — `crates/app/src/ui/window/caption.rs`

<a id="f0-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 118 |
| Bytes | 4409 (4.3 KiB) |
| Top-level items | 9 |
| Items (nested included) | 9 |
| Functions & methods | 4 |
| Free functions | 4 — 4 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 4 / 4 (100.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `windows_caption_cluster` — 56 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f0-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 4 | 108 | 91.5% |
| use | 1 | 1 | 0.8% |
| module attr | 4 | 4 | 3.4% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 4 — `&self` 0, `&mut self` 0, `self` 0, no receiver 4, `async` 0
- **Visibility**: 0 `pub`, 4 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 4 / 4 (100.0%) of documentable items

<a id="f0-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use caption::*;` in `… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–63          56  fn            pub(super)   windows_caption_cluster                                          
    65–93          29  fn            pub(super)   caption_button                                                   
    95–110         16  fn            pub(super)   floating_windows_caption                                         
   112–118          7  fn            pub(super)   floating_windows_caption                                         
```

<a id="f0-impls"></a>

### Impls

_No impl blocks._

<a id="f0-traits"></a>

### Traits

_No trait definitions._

<a id="f0-fns"></a>

### Free functions

4 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–63 | 56 | pub(super) | 1 | 3 | `windows_caption_cluster` | The caption cluster for `window`: an empty drag strip, then minimize, maximize/restore, close. |
| 65–93 | 29 | pub(super) | 1 | 4 | `caption_button` | cfg(target_os = "windows") · One caption button. |
| 95–110 | 16 | pub(super) | 0 | 2 | `floating_windows_caption` | cfg(target_os = "windows") · The caption for a window with no topbar of its own, pinned to its top-right corner. |
| 112–118 | 7 | pub(super) | 0 | 0 | `floating_windows_caption` | cfg(not(target_os = "windows")) · macOS counterpart of [`floating_windows_caption`]: nothing, because the traffic lights are already |

<a id="f0-types"></a>

### Types

_No type definitions._

<a id="f0-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f0-mods"></a>

### Modules

_No modules._

<a id="f0-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f0-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f0-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 8–63 | 56 | pub(super) | — | 1 | 3 | `windows_caption_cluster` | — |
| 65–93 | 29 | pub(super) | — | 1 | 4 | `caption_button` | — |
| 95–110 | 16 | pub(super) | — | 0 | 2 | `floating_windows_caption` | — |
| 112–118 | 7 | pub(super) | — | 0 | 0 | `floating_windows_caption` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 65–93 | 29 | 4 | 1 | `caption_button` | — |
| 8–63 | 56 | 3 | 1 | `windows_caption_cluster` | — |
| 95–110 | 16 | 2 | 0 | `floating_windows_caption` | — |
| 112–118 | 7 | 0 | 0 | `floating_windows_caption` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 8–63 | 56 | 1 | 2 | 3 | `windows_caption_cluster` | — |
| 65–93 | 29 | 1 | 2 | 4 | `caption_button` | — |
| 95–110 | 16 | 0 | 1 | 2 | `floating_windows_caption` | — |
| 112–118 | 7 | 0 | 1 | 0 | `floating_windows_caption` | — |

<a id="f0-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

4 node(s), 2 resolved edge(s). 25 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `floating_windows_caption` | 2 | `cfg` alternatives | (top level):95, (top level):112 |

**Isolated** — 1 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `floating_windows_caption` | fn | 112–118 | pub(super) | — |

</details>

<a id="f0-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f0-docs"></a>

### Documentation coverage

4 / 4 (100.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 4 | 4 | 100.0% | 22 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f0-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–63 | pub(super) | fn | `windows_caption_cluster` | `pub(super) fn windows_caption_cluster(window: &Window) -> Option<gpui::Div>` |
| 65–93 | pub(super) | fn | `caption_button` | `pub(super) fn caption_button(id: &'static str, icon_path: &'static str, area: WindowControlArea, danger: bool) -> gpui:…` |
| 95–110 | pub(super) | fn | `floating_windows_caption` | `pub(super) fn floating_windows_caption(window: &Window) -> Option<gpui::Div>` |
| 112–118 | pub(super) | fn | `floating_windows_caption` | `pub(super) fn floating_windows_caption(window: &Window) -> Option<gpui::Div>` |

<a id="f0-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f0-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f0-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 5 | 4.2% |
| Comment | 31 | 26.3% |
| Code | 82 | 69.5% |
| Total | 118 | 100% |

- Inside a top-level item (attributes and doc comments included): **113** (95.8%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f0-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f0-index"></a>

### Index A–Z

Every item, alphabetically. 9 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use caption::*;`…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use caption`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `caption_button` | fn | 65–93 | 29 | pub(super) | — |
| `floating_windows_caption` | fn | 95–110 | 16 | pub(super) | — |
| `floating_windows_caption` | fn | 112–118 | 7 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `windows_caption_cluster` | fn | 8–63 | 56 | pub(super) | — |

</details>

<a id="f0-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/caption.rs` -o `crates/app/src/ui/window/caption.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f1"></a>

## File 2 — `crates/app/src/ui/window/editor_page_math.rs`

<a id="f1-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 220 |
| Bytes | 11237 (11.0 KiB) |
| Top-level items | 14 |
| Items (nested included) | 15 |
| Functions & methods | 8 |
| Free functions | 7 — 7 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 0 |
| Types | 1 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 9 / 10 (90.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `editor_page_offset_for_y` — 82 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `EditorPagePath` | struct | 148–171 | 24 | 10.9% | 3 members |
| `impl EditorPagePath` | impl | 173–182 | 10 | 4.5% | 1 items |

<a id="f1-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 7 | 171 | 77.7% |
| method | 1 | 8 | 3.6% |
| struct | 1 | 24 | 10.9% |
| impl | 1 | 10 | 4.5% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 1.8% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 8 — `&self` 0, `&mut self` 0, `self` 1, no receiver 7, `async` 0
- **Visibility**: 0 `pub`, 9 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 6 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 9 / 10 (90.0%) of documentable items

<a id="f1-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use editor_page_math:… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–24          17  fn            pub(super)   editor_scroll_eased                                              
    26–43          18  fn            pub(super)   editor_scroll_tween_line                                         
    45–63          19  fn            pub(super)   editor_page_target_y                                             
    65–146         82  fn            pub(super)   editor_page_offset_for_y                                         
   148–171         24  struct        pub(super)   EditorPagePath                                                   
   173–182         10  impl          —            impl EditorPagePath                                              → [impl](#f1-at-173)
   184–196         13  fn            pub(super)   editor_page_down_path                                            
   198–212         15  fn            pub(super)   editor_page_up_path                                              
   214–220          7  fn            pub(super)   editor_list_offsets_match                                        
```

<a id="f1-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl EditorPagePath`](#f1-at-173) | impl | 173–182 | 10 | 4.5% | 1 | 1 |

<a id="f1-at-173"></a>

#### `impl EditorPagePath` — lines 173–182 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 174–181 | 8 | pub(super) | self | 0 | 0 | `at` | The offset one frame of the turn lands on, `eased` being the curve's progress in `0.0..=1.0`. |

<a id="f1-traits"></a>

### Traits

_No trait definitions._

<a id="f1-fns"></a>

### Free functions

7 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–24 | 17 | pub(super) | 0 | 0 | `editor_scroll_eased` | How far along its travel an editor scroll tween is at `step` of `frames`, in `0.0..=1.0`. |
| 26–43 | 18 | pub(super) | 1 | 2 | `editor_scroll_tween_line` | The source line an editor scroll tween should be showing at `step` of `frames`. |
| 45–63 | 19 | pub(super) | 0 | 0 | `editor_page_target_y` | The y a page turn puts at the top of the viewport: one viewport on, less the overlap. |
| 65–146 | 82 | pub(super) | 4 | 2 | `editor_page_offset_for_y` | The list offset that puts `target_y` at the top of the viewport. |
| 184–196 | 13 | pub(super) | 0 | 0 | `editor_page_down_path` | The line a page down travels: from the reader to one page *below* them. |
| 198–212 | 15 | pub(super) | 0 | 0 | `editor_page_up_path` | The line a page up travels: from one page *above* the remembered destination down onto it. |
| 214–220 | 7 | pub(super) | 0 | 0 | `editor_list_offsets_match` | Whether two list offsets name the same position, to within the sub-pixel slack a layout round |

<a id="f1-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 148–171 | 24 | pub(super) | struct | `EditorPagePath` | 3 | Clone, Copy, Debug | The straight line a page turn travels, named as one scalar offset into one item. |

<a id="f1-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `EditorPagePath` struct | field | `anchor` | `usize` | 165 | — | The item the whole path is expressed in. Its top is at or above both `from` and `to`. |
| `EditorPagePath` struct | field | `from` | `f32` | 167 | — | The offset into `anchor` the turn starts at, in pixels. |
| `EditorPagePath` struct | field | `to` | `f32` | 169 | — | The offset into `anchor` the turn arrives at, in pixels. |

<a id="f1-mods"></a>

### Modules

_No modules._

<a id="f1-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f1-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f1-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 65–146 | 82 | pub(super) | — | 4 | 2 | `editor_page_offset_for_y` | — |
| 45–63 | 19 | pub(super) | — | 0 | 0 | `editor_page_target_y` | — |
| 26–43 | 18 | pub(super) | — | 1 | 2 | `editor_scroll_tween_line` | — |
| 8–24 | 17 | pub(super) | — | 0 | 0 | `editor_scroll_eased` | — |
| 198–212 | 15 | pub(super) | — | 0 | 0 | `editor_page_up_path` | — |
| 184–196 | 13 | pub(super) | — | 0 | 0 | `editor_page_down_path` | — |
| 174–181 | 8 | pub(super) | self | 0 | 0 | `at` | `impl EditorPagePath` |
| 214–220 | 7 | pub(super) | — | 0 | 0 | `editor_list_offsets_match` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 65–146 | 82 | 2 | 4 | `editor_page_offset_for_y` | — |
| 26–43 | 18 | 2 | 1 | `editor_scroll_tween_line` | — |
| 45–63 | 19 | 0 | 0 | `editor_page_target_y` | — |
| 8–24 | 17 | 0 | 0 | `editor_scroll_eased` | — |
| 198–212 | 15 | 0 | 0 | `editor_page_up_path` | — |
| 184–196 | 13 | 0 | 0 | `editor_page_down_path` | — |
| 174–181 | 8 | 0 | 0 | `at` | `impl EditorPagePath` |
| 214–220 | 7 | 0 | 0 | `editor_list_offsets_match` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 65–146 | 82 | 4 | 5 | 2 | `editor_page_offset_for_y` | — |
| 26–43 | 18 | 1 | 2 | 2 | `editor_scroll_tween_line` | — |
| 45–63 | 19 | 0 | 1 | 0 | `editor_page_target_y` | — |
| 8–24 | 17 | 0 | 1 | 0 | `editor_scroll_eased` | — |
| 198–212 | 15 | 0 | 1 | 0 | `editor_page_up_path` | — |
| 184–196 | 13 | 0 | 1 | 0 | `editor_page_down_path` | — |
| 174–181 | 8 | 0 | 1 | 0 | `at` | `impl EditorPagePath` |
| 214–220 | 7 | 0 | 1 | 0 | `editor_list_offsets_match` | — |

<a id="f1-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

8 node(s), 1 resolved edge(s). 10 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 6 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `editor_page_target_y` | fn | 45–63 | pub(super) | — |
| `editor_page_offset_for_y` | fn | 65–146 | pub(super) | — |
| `at` | method | 174–181 | pub(super) | `impl EditorPagePath` |
| `editor_page_down_path` | fn | 184–196 | pub(super) | — |
| `editor_page_up_path` | fn | 198–212 | pub(super) | — |
| `editor_list_offsets_match` | fn | 214–220 | pub(super) | — |

</details>

<a id="f1-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f1-docs"></a>

### Documentation coverage

9 / 10 (90.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 7 | 7 | 100.0% | 68 |
| method | 1 | 1 | 100.0% | 1 |
| struct | 1 | 1 | 100.0% | 15 |
| impl | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f1-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–24 | pub(super) | fn | `editor_scroll_eased` | `pub(super) fn editor_scroll_eased(step: u8, frames: u8) -> f32` |
| 26–43 | pub(super) | fn | `editor_scroll_tween_line` | `pub(super) fn editor_scroll_tween_line(start_line: usize, target_line: usize, step: u8, frames: u8) -> usize` |
| 45–63 | pub(super) | fn | `editor_page_target_y` | `pub(super) fn editor_page_target_y(viewport_bottom: f32, viewport_height: f32, overlap_px: f32) -> Option<f32>` |
| 65–146 | pub(super) | fn | `editor_page_offset_for_y` | `pub(super) fn editor_page_offset_for_y(rows: &[EditorPointerRowLayout], item_count: usize, viewport_top: f32, viewport_…` |
| 148–171 | pub(super) | struct | `EditorPagePath` | `struct EditorPagePath` |
| 174–181 | pub(super) | method | `at` | `pub(super) fn at(self, eased: f32) -> ListOffset` |
| 184–196 | pub(super) | fn | `editor_page_down_path` | `pub(super) fn editor_page_down_path(current: ListOffset, step: f32) -> EditorPagePath` |
| 198–212 | pub(super) | fn | `editor_page_up_path` | `pub(super) fn editor_page_up_path(destination: ListOffset, step: f32) -> EditorPagePath` |
| 214–220 | pub(super) | fn | `editor_list_offsets_match` | `pub(super) fn editor_list_offsets_match(left: ListOffset, right: ListOffset) -> bool` |

<a id="f1-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f1-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f1-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 13 | 5.9% |
| Comment | 106 | 48.2% |
| Code | 101 | 45.9% |
| Total | 220 | 100% |

- Inside a top-level item (attributes and doc comments included): **210** (95.5%)
- Outside every top-level item: **10** — 10 blank, 0 comment, 0 code

<a id="f1-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f1-index"></a>

### Index A–Z

Every item, alphabetically. 15 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use editor_page_m…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use editor_page_math`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `EditorPagePath` | struct | 148–171 | 24 | pub(super) | — |
| `at` | method | 174–181 | 8 | pub(super) | `impl EditorPagePath` |
| `editor_list_offsets_match` | fn | 214–220 | 7 | pub(super) | — |
| `editor_page_down_path` | fn | 184–196 | 13 | pub(super) | — |
| `editor_page_offset_for_y` | fn | 65–146 | 82 | pub(super) | — |
| `editor_page_target_y` | fn | 45–63 | 19 | pub(super) | — |
| `editor_page_up_path` | fn | 198–212 | 15 | pub(super) | — |
| `editor_scroll_eased` | fn | 8–24 | 17 | pub(super) | — |
| `editor_scroll_tween_line` | fn | 26–43 | 18 | pub(super) | — |
| `impl EditorPagePath` | impl | 173–182 | 10 | — | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f1-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/editor_page_math.rs` -o `crates/app/src/ui/window/editor_page_math.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f2"></a>

## File 3 — `crates/app/src/ui/window/editor_render.rs`

<a id="f2-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 1368 |
| Bytes | 59804 (58.4 KiB) |
| Top-level items | 11 |
| Items (nested included) | 11 |
| Functions & methods | 6 |
| Free functions | 6 — 6 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 6 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `render_editor_block` — 937 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f2-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 6 | 1356 | 99.1% |
| use | 1 | 1 | 0.1% |
| module attr | 4 | 4 | 0.3% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 6 — `&self` 0, `&mut self` 0, `self` 0, no receiver 6, `async` 0
- **Visibility**: 0 `pub`, 6 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 6 (0.0%) of documentable items

<a id="f2-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use editor_render::*;… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–28          21  fn            pub(super)   editor_shaped_number_canvas                                      
    30–54          25  fn            pub(super)   editor_shaped_line_canvas                                        
    56–112         57  fn            pub(super)   render_editor_surface_scrollbar                                  
   114–144         31  fn            pub(super)   inline_title_styled_text                                         
   146–430        285  fn            pub(super)   render_inline_title_block                                        
   432–1368       937  fn            pub(super)   render_editor_block                                              
```

<a id="f2-impls"></a>

### Impls

_No impl blocks._

<a id="f2-traits"></a>

### Traits

_No trait definitions._

<a id="f2-fns"></a>

### Free functions

6 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–28 | 21 | pub(super) | 0 | 2 | `editor_shaped_number_canvas` | — |
| 30–54 | 25 | pub(super) | 0 | 2 | `editor_shaped_line_canvas` | — |
| 56–112 | 57 | pub(super) | 0 | 4 | `render_editor_surface_scrollbar` | — |
| 114–144 | 31 | pub(super) | 4 | 2 | `inline_title_styled_text` | — |
| 146–430 | 285 | pub(super) | 13 | 9 | `render_inline_title_block` | — |
| 432–1368 | 937 | pub(super) | 86 | 16 | `render_editor_block` | — |

<a id="f2-types"></a>

### Types

_No type definitions._

<a id="f2-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f2-mods"></a>

### Modules

_No modules._

<a id="f2-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f2-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f2-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 432–1368 | 937 | pub(super) | — | 86 | 16 | `render_editor_block` | — |
| 146–430 | 285 | pub(super) | — | 13 | 9 | `render_inline_title_block` | — |
| 56–112 | 57 | pub(super) | — | 0 | 4 | `render_editor_surface_scrollbar` | — |
| 114–144 | 31 | pub(super) | — | 4 | 2 | `inline_title_styled_text` | — |
| 30–54 | 25 | pub(super) | — | 0 | 2 | `editor_shaped_line_canvas` | — |
| 8–28 | 21 | pub(super) | — | 0 | 2 | `editor_shaped_number_canvas` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 432–1368 | 937 | 16 | 86 | `render_editor_block` | — |
| 146–430 | 285 | 9 | 13 | `render_inline_title_block` | — |
| 56–112 | 57 | 4 | 0 | `render_editor_surface_scrollbar` | — |
| 114–144 | 31 | 2 | 4 | `inline_title_styled_text` | — |
| 30–54 | 25 | 2 | 0 | `editor_shaped_line_canvas` | — |
| 8–28 | 21 | 2 | 0 | `editor_shaped_number_canvas` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 432–1368 | 937 | 86 | 87 | 16 | `render_editor_block` | — |
| 146–430 | 285 | 13 | 14 | 9 | `render_inline_title_block` | — |
| 114–144 | 31 | 4 | 5 | 2 | `inline_title_styled_text` | — |
| 56–112 | 57 | 0 | 1 | 4 | `render_editor_surface_scrollbar` | — |
| 30–54 | 25 | 0 | 1 | 2 | `editor_shaped_line_canvas` | — |
| 8–28 | 21 | 0 | 1 | 2 | `editor_shaped_number_canvas` | — |

<a id="f2-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

6 node(s), 3 resolved edge(s). 203 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 1 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `render_editor_surface_scrollbar` | fn | 56–112 | pub(super) | — |

</details>

<a id="f2-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f2-docs"></a>

### Documentation coverage

0 / 6 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 6 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 6 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–28 | pub(super) | fn | `editor_shaped_number_canvas` | — |
| 30–54 | pub(super) | fn | `editor_shaped_line_canvas` | — |
| 56–112 | pub(super) | fn | `render_editor_surface_scrollbar` | — |
| 114–144 | pub(super) | fn | `inline_title_styled_text` | — |
| 146–430 | pub(super) | fn | `render_inline_title_block` | — |
| 432–1368 | pub(super) | fn | `render_editor_block` | — |

<a id="f2-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–28 | pub(super) | fn | `editor_shaped_number_canvas` | `pub(super) fn editor_shaped_number_canvas(line: Arc<ShapedLine>, line_height: Pixels, right_padding: Pixels) -> impl In…` |
| 30–54 | pub(super) | fn | `editor_shaped_line_canvas` | `pub(super) fn editor_shaped_line_canvas(line: Arc<ShapedLine>, line_height: Pixels) -> (impl IntoElement, EditorTextLay…` |
| 56–112 | pub(super) | fn | `render_editor_surface_scrollbar` | `pub(super) fn render_editor_surface_scrollbar(workspace: &WorkspaceWindow, weak: WeakEntity<WorkspaceWindow>) -> gpui::…` |
| 114–144 | pub(super) | fn | `inline_title_styled_text` | `pub(super) fn inline_title_styled_text(value: String, selection: Option<Range<usize>>) -> StyledText` |
| 146–430 | pub(super) | fn | `render_inline_title_block` | `pub(super) fn render_inline_title_block(workspace: &WorkspaceWindow, weak: gpui::WeakEntity<WorkspaceWindow>, window: &…` |
| 432–1368 | pub(super) | fn | `render_editor_block` | `pub(super) fn render_editor_block(block: &VisualBlock, source: &str, index: usize, block_count: usize, prepared: Arc<ed…` |

<a id="f2-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f2-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f2-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 17 | 1.2% |
| Comment | 106 | 7.7% |
| Code | 1245 | 91.0% |
| Total | 1368 | 100% |

- Inside a top-level item (attributes and doc comments included): **1361** (99.5%)
- Outside every top-level item: **7** — 7 blank, 0 comment, 0 code

<a id="f2-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`render_editor_block` is 937 lines** (432–1368) with 86 branches. Long and branchy: the body is doing several jobs at once.

2. **`render_inline_title_block` is 285 lines** (146–430) with 13 branches. Long and branchy: the body is doing several jobs at once.

3. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

4. **6 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f2-docs)

5. **`render_editor_block` nests 16 deep** (432–1368). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

6. **`render_inline_title_block` nests 9 deep** (146–430). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

7. **`render_editor_block` has 86 branches** (432–1368). The number of paths through it is what a test has to cover.

<a id="f2-index"></a>

### Index A–Z

Every item, alphabetically. 11 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use editor_render…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use editor_render`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `editor_shaped_line_canvas` | fn | 30–54 | 25 | pub(super) | — |
| `editor_shaped_number_canvas` | fn | 8–28 | 21 | pub(super) | — |
| `inline_title_styled_text` | fn | 114–144 | 31 | pub(super) | — |
| `render_editor_block` | fn | 432–1368 | 937 | pub(super) | — |
| `render_editor_surface_scrollbar` | fn | 56–112 | 57 | pub(super) | — |
| `render_inline_title_block` | fn | 146–430 | 285 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f2-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/editor_render.rs` -o `crates/app/src/ui/window/editor_render.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f3"></a>

## File 4 — `crates/app/src/ui/window/find_helpers.rs`

<a id="f3-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 198 |
| Bytes | 9822 (9.6 KiB) |
| Top-level items | 10 |
| Items (nested included) | 10 |
| Functions & methods | 5 |
| Free functions | 5 — 5 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 4 / 5 (80.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `find_match_outline_overlay` — 81 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f3-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 5 | 187 | 94.4% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 2.0% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 5 — `&self` 0, `&mut self` 0, `self` 0, no receiver 5, `async` 0
- **Visibility**: 0 `pub`, 5 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 4 / 5 (80.0%) of documentable items

<a id="f3-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use find_helpers::*;`… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–44          37  fn            pub(super)   find_regex_shaded_ranges                                         
    46–73          28  fn            pub(super)   find_field_text_run                                              
    75–102         28  fn            pub(super)   find_count_label                                                 
   104–184         81  fn            pub(super)   find_match_outline_overlay                                       
   186–198         13  fn            pub(super)   clip_highlights                                                  
```

<a id="f3-impls"></a>

### Impls

_No impl blocks._

<a id="f3-traits"></a>

### Traits

_No trait definitions._

<a id="f3-fns"></a>

### Free functions

5 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–44 | 37 | pub(super) | 3 | 2 | `find_regex_shaded_ranges` | The byte ranges of `text` that a regex reads as syntax rather than as text to search for. |
| 46–73 | 28 | pub(super) | 1 | 3 | `find_field_text_run` | One segment of a find field, with the pattern's syntax drawn a shade lighter than the rest. |
| 75–102 | 28 | pub(super) | 1 | 1 | `find_count_label` | How a replacement is reported on the bar's strip. |
| 104–184 | 81 | pub(super) | 4 | 5 | `find_match_outline_overlay` | The outline quads for the find matches that fall inside one shaped layout. |
| 186–198 | 13 | pub(super) | 0 | 3 | `clip_highlights` | — |

<a id="f3-types"></a>

### Types

_No type definitions._

<a id="f3-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f3-mods"></a>

### Modules

_No modules._

<a id="f3-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f3-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f3-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 104–184 | 81 | pub(super) | — | 4 | 5 | `find_match_outline_overlay` | — |
| 8–44 | 37 | pub(super) | — | 3 | 2 | `find_regex_shaded_ranges` | — |
| 46–73 | 28 | pub(super) | — | 1 | 3 | `find_field_text_run` | — |
| 75–102 | 28 | pub(super) | — | 1 | 1 | `find_count_label` | — |
| 186–198 | 13 | pub(super) | — | 0 | 3 | `clip_highlights` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 104–184 | 81 | 5 | 4 | `find_match_outline_overlay` | — |
| 46–73 | 28 | 3 | 1 | `find_field_text_run` | — |
| 186–198 | 13 | 3 | 0 | `clip_highlights` | — |
| 8–44 | 37 | 2 | 3 | `find_regex_shaded_ranges` | — |
| 75–102 | 28 | 1 | 1 | `find_count_label` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 104–184 | 81 | 4 | 5 | 5 | `find_match_outline_overlay` | — |
| 8–44 | 37 | 3 | 4 | 2 | `find_regex_shaded_ranges` | — |
| 46–73 | 28 | 1 | 2 | 3 | `find_field_text_run` | — |
| 75–102 | 28 | 1 | 2 | 1 | `find_count_label` | — |
| 186–198 | 13 | 0 | 1 | 3 | `clip_highlights` | — |

<a id="f3-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

5 node(s), 1 resolved edge(s). 42 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 3 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `find_count_label` | fn | 75–102 | pub(super) | — |
| `find_match_outline_overlay` | fn | 104–184 | pub(super) | — |
| `clip_highlights` | fn | 186–198 | pub(super) | — |

</details>

<a id="f3-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f3-docs"></a>

### Documentation coverage

4 / 5 (80.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 5 | 4 | 80.0% | 66 |

**Non-private items with no doc comment** — 1 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 186–198 | pub(super) | fn | `clip_highlights` | — |

<a id="f3-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–44 | pub(super) | fn | `find_regex_shaded_ranges` | `pub(super) fn find_regex_shaded_ranges(text: &str) -> Vec<Range<usize>>` |
| 46–73 | pub(super) | fn | `find_field_text_run` | `pub(super) fn find_field_text_run(text: &str, shade_pattern_syntax: bool) -> StyledText` |
| 75–102 | pub(super) | fn | `find_count_label` | `pub(super) fn find_count_label(active_index: usize, total: usize) -> String` |
| 104–184 | pub(super) | fn | `find_match_outline_overlay` | `pub(super) fn find_match_outline_overlay(layout: EditorTextLayout, visible_offset: usize, ranges: &[Range<usize>], acti…` |
| 186–198 | pub(super) | fn | `clip_highlights` | `pub(super) fn clip_highlights(highlights: &[(std::ops::Range<usize>, HighlightStyle)], slice: std::ops::Range<usize>) -…` |

<a id="f3-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f3-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f3-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 6 | 3.0% |
| Comment | 83 | 41.9% |
| Code | 109 | 55.1% |
| Total | 198 | 100% |

- Inside a top-level item (attributes and doc comments included): **192** (97.0%)
- Outside every top-level item: **6** — 6 blank, 0 comment, 0 code

<a id="f3-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **1 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f3-docs)

<a id="f3-index"></a>

### Index A–Z

Every item, alphabetically. 10 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use find_helpers:…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use find_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `clip_highlights` | fn | 186–198 | 13 | pub(super) | — |
| `find_count_label` | fn | 75–102 | 28 | pub(super) | — |
| `find_field_text_run` | fn | 46–73 | 28 | pub(super) | — |
| `find_match_outline_overlay` | fn | 104–184 | 81 | pub(super) | — |
| `find_regex_shaded_ranges` | fn | 8–44 | 37 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f3-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/find_helpers.rs` -o `crates/app/src/ui/window/find_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f4"></a>

## File 5 — `crates/app/src/ui/window/fmt.rs`

<a id="f4-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 127 |
| Bytes | 4523 (4.4 KiB) |
| Top-level items | 12 |
| Items (nested included) | 13 |
| Functions & methods | 7 |
| Free functions | 7 — 7 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 8 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `breadcrumb_parts` — 27 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f4-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 7 | 111 | 87.4% |
| const | 1 | 1 | 0.8% |
| use | 1 | 1 | 0.8% |
| module attr | 4 | 4 | 3.1% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 7 — `&self` 0, `&mut self` 0, `self` 0, no receiver 7, `async` 0
- **Visibility**: 0 `pub`, 7 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 6 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 8 (0.0%) of documentable items

<a id="f4-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use fmt::*;` in `mod.… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–15           8  fn            pub(super)   git_auto_commit_interval_label                                   
    17–43          27  fn            pub(super)   breadcrumb_parts                                                 
    45–56          12  fn            pub(super)   middle_ellipsis                                                  
    58–77          20  fn            pub(super)   relative_modified_label                                          
    79–95          17  fn            pub(super)   soft_wrap_filename                                               
    97–111         15  fn            pub(super)   utc_timestamp_label                                              
   116–127         12  fn            pub(super)   civil_from_days                                                  
```

<a id="f4-impls"></a>

### Impls

_No impl blocks._

<a id="f4-traits"></a>

### Traits

_No trait definitions._

<a id="f4-fns"></a>

### Free functions

7 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–15 | 8 | pub(super) | 4 | 1 | `git_auto_commit_interval_label` | — |
| 17–43 | 27 | pub(super) | 4 | 1 | `breadcrumb_parts` | — |
| 45–56 | 12 | pub(super) | 1 | 1 | `middle_ellipsis` | — |
| 58–77 | 20 | pub(super) | 4 | 5 | `relative_modified_label` | — |
| 79–95 | 17 | pub(super) | 3 | 3 | `soft_wrap_filename` | — |
| 97–111 | 15 | pub(super) | 0 | 1 | `utc_timestamp_label` | — |
| 116–127 | 12 | pub(super) | 3 | 2 | `civil_from_days` | — |

<a id="f4-types"></a>

### Types

_No type definitions._

<a id="f4-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f4-mods"></a>

### Modules

_No modules._

<a id="f4-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 80–80 | — | const | `MAX_RUN` | `const MAX_RUN: usize` | — |

<a id="f4-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f4-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 17–43 | 27 | pub(super) | — | 4 | 1 | `breadcrumb_parts` | — |
| 58–77 | 20 | pub(super) | — | 4 | 5 | `relative_modified_label` | — |
| 79–95 | 17 | pub(super) | — | 3 | 3 | `soft_wrap_filename` | — |
| 97–111 | 15 | pub(super) | — | 0 | 1 | `utc_timestamp_label` | — |
| 45–56 | 12 | pub(super) | — | 1 | 1 | `middle_ellipsis` | — |
| 116–127 | 12 | pub(super) | — | 3 | 2 | `civil_from_days` | — |
| 8–15 | 8 | pub(super) | — | 4 | 1 | `git_auto_commit_interval_label` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 58–77 | 20 | 5 | 4 | `relative_modified_label` | — |
| 79–95 | 17 | 3 | 3 | `soft_wrap_filename` | — |
| 116–127 | 12 | 2 | 3 | `civil_from_days` | — |
| 17–43 | 27 | 1 | 4 | `breadcrumb_parts` | — |
| 97–111 | 15 | 1 | 0 | `utc_timestamp_label` | — |
| 45–56 | 12 | 1 | 1 | `middle_ellipsis` | — |
| 8–15 | 8 | 1 | 4 | `git_auto_commit_interval_label` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 17–43 | 27 | 4 | 5 | 1 | `breadcrumb_parts` | — |
| 58–77 | 20 | 4 | 5 | 5 | `relative_modified_label` | — |
| 8–15 | 8 | 4 | 5 | 1 | `git_auto_commit_interval_label` | — |
| 79–95 | 17 | 3 | 4 | 3 | `soft_wrap_filename` | — |
| 116–127 | 12 | 3 | 4 | 2 | `civil_from_days` | — |
| 45–56 | 12 | 1 | 2 | 1 | `middle_ellipsis` | — |
| 97–111 | 15 | 0 | 1 | 1 | `utc_timestamp_label` | — |

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 17–43 | 27 | 1 | `breadcrumb_parts` | — |

<a id="f4-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

7 node(s), 2 resolved edge(s). 36 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 3 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `git_auto_commit_interval_label` | fn | 8–15 | pub(super) | — |
| `relative_modified_label` | fn | 58–77 | pub(super) | — |
| `soft_wrap_filename` | fn | 79–95 | pub(super) | — |

</details>

<a id="f4-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f4-docs"></a>

### Documentation coverage

0 / 8 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 7 | 0 | 0.0% | 0 |
| const | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 7 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–15 | pub(super) | fn | `git_auto_commit_interval_label` | — |
| 17–43 | pub(super) | fn | `breadcrumb_parts` | — |
| 45–56 | pub(super) | fn | `middle_ellipsis` | — |
| 58–77 | pub(super) | fn | `relative_modified_label` | — |
| 79–95 | pub(super) | fn | `soft_wrap_filename` | — |
| 97–111 | pub(super) | fn | `utc_timestamp_label` | — |
| 116–127 | pub(super) | fn | `civil_from_days` | — |

<a id="f4-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–15 | pub(super) | fn | `git_auto_commit_interval_label` | `pub(super) fn git_auto_commit_interval_label(minutes: u32) -> String` |
| 17–43 | pub(super) | fn | `breadcrumb_parts` | `pub(super) fn breadcrumb_parts(path: &str, budget: usize) -> Vec<String>` |
| 45–56 | pub(super) | fn | `middle_ellipsis` | `pub(super) fn middle_ellipsis(value: &str, max_chars: usize) -> String` |
| 58–77 | pub(super) | fn | `relative_modified_label` | `pub(super) fn relative_modified_label(value: Option<SystemTime>) -> String` |
| 79–95 | pub(super) | fn | `soft_wrap_filename` | `pub(super) fn soft_wrap_filename(value: &str) -> String` |
| 97–111 | pub(super) | fn | `utc_timestamp_label` | `pub(super) fn utc_timestamp_label(value: Option<SystemTime>) -> String` |
| 116–127 | pub(super) | fn | `civil_from_days` | `pub(super) fn civil_from_days(days_since_unix_epoch: i64) -> (i64, i64, i64)` |

<a id="f4-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f4-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f4-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 9 | 7.1% |
| Comment | 6 | 4.7% |
| Code | 112 | 88.2% |
| Total | 127 | 100% |

- Inside a top-level item (attributes and doc comments included): **116** (91.3%)
- Outside every top-level item: **11** — 9 blank, 2 comment, 0 code

**`//` comments that belong to no item** — 1 block(s), the file's own section dividers
and free-floating notes. They are the author's map; comparing them with the one above is
often the fastest way to find a section that has outgrown its comment.

| Lines | Comment |
|---|---|
| 113–114 | // Howard Hinnant's civil-from-days transform. Keeping this tiny formatter local avoids pulling a |

<a id="f4-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **7 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f4-docs)

3. **1 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

<a id="f4-index"></a>

### Index A–Z

Every item, alphabetically. 13 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use fmt::*;` in `…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use fmt`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `MAX_RUN` | const | 80–80 | 1 | — | `soft_wrap_filename` |
| `breadcrumb_parts` | fn | 17–43 | 27 | pub(super) | — |
| `civil_from_days` | fn | 116–127 | 12 | pub(super) | — |
| `git_auto_commit_interval_label` | fn | 8–15 | 8 | pub(super) | — |
| `middle_ellipsis` | fn | 45–56 | 12 | pub(super) | — |
| `relative_modified_label` | fn | 58–77 | 20 | pub(super) | — |
| `soft_wrap_filename` | fn | 79–95 | 17 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `utc_timestamp_label` | fn | 97–111 | 15 | pub(super) | — |

</details>

<a id="f4-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/fmt.rs` -o `crates/app/src/ui/window/fmt.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f5"></a>

## File 6 — `crates/app/src/ui/window/iteration27_rename_tests.rs`

<a id="f5-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 451 |
| Bytes | 20230 (19.8 KiB) |
| Top-level items | 23 |
| Items (nested included) | 23 |
| Functions & methods | 21 |
| Free functions | 21 — 21 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 21 in 0 test module(s) |
| Doc coverage | 16 / 21 (76.2%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 83 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` — 46 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f5-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 21 | 428 | 94.9% |
| use | 2 | 2 | 0.4% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 21 — `&self` 0, `&mut self` 0, `self` 0, no receiver 21, `async` 0
- **Visibility**: 0 `pub`, 0 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 23 private
- **Tests**: 21 covering 428 lines (94.9%) of the file
- **Documentation**: 16 / 21 (76.2%) of documentable items

<a id="f5-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  use           —            super::*                                                         
     2–2            1  use           —            inkvault_core::vault::model::FileObservation                     
     4–11           8  fn            —            long_tree_rename_scroll_keeps_caret_inside_viewport              
    13–28          16  fn            —            inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_r… 
    30–48          19  fn            —            spoken_line_estimate_maps_audio_fraction_onto_the_chunk_charact… 
    50–68          19  fn            —            paused_read_aloud_position_is_frozen_at_the_pause                
    70–92          23  fn            —            a_wrap_boundary_byte_opens_the_row_below_it                      
    94–105         12  fn            —            spoken_estimate_ignores_the_markup_the_synthesizer_never_sees    
   107–129         23  fn            —            a_scaled_length_carries_the_same_factor_as_the_text_it_holds     
   131–142         12  fn            —            a_scaled_length_is_its_nominal_value_at_the_reference_font_size  
   144–163         20  fn            —            a_scaled_length_grows_with_the_font_size_and_the_zoom            
   165–168          4  fn            —            short_inline_title_name_never_scrolls                            
   170–198         29  fn            —            a_rename_lane_prefers_its_measured_width_over_its_estimate       
   200–216         17  fn            —            an_over_estimated_lane_is_what_left_the_caret_off_the_edge       
   218–248         31  fn            —            a_selection_highlight_falls_in_one_half_of_the_caret_split       
   250–283         34  fn            —            a_tab_ground_is_the_theme_surface_until_a_label_tints_it         
   285–307         23  fn            —            editor_fullscreen_remembers_whether_read_aloud_was_visible       
   309–319         11  fn            —            rename_target_preserves_file_extension_but_not_folder_suffixes   
   321–343         23  fn            —            watcher_echo_is_only_recognized_for_matching_delete_create_pair  
   345–390         46  fn            —            same_numeric_tree_version_does_not_reuse_projection_for_a_new_s… 
   392–403         12  fn            —            a_flat_preview_collapses_line_breaks_to_single_spaces            
   405–430         26  fn            —            a_flat_preview_is_capped_at_128_characters_and_marks_the_cut     
   432–451         20  fn            —            a_flat_preview_window_is_clamped_to_the_rows_it_has              
```

<a id="f5-impls"></a>

### Impls

_No impl blocks._

<a id="f5-traits"></a>

### Traits

_No trait definitions._

<a id="f5-fns"></a>

### Free functions

21 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 4–11 | 8 | — | 0 | 0 | `long_tree_rename_scroll_keeps_caret_inside_viewport` | test |
| 13–28 | 16 | — | 0 | 0 | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | test · The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted |
| 30–48 | 19 | — | 0 | 0 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | test · The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio |
| 50–68 | 19 | — | 0 | 0 | `paused_read_aloud_position_is_frozen_at_the_pause` | test · Pausing must freeze the in-chunk position rather than let it keep growing with wall time. |
| 70–92 | 23 | — | 0 | 0 | `a_wrap_boundary_byte_opens_the_row_below_it` | test · The band's row is the row the character is *painted* on, and a wrap boundary byte is painted |
| 94–105 | 12 | — | 0 | 0 | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | test · The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source |
| 107–129 | 23 | — | 2 | 2 | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | test · A length that has to hold a line of text must carry the same factor that text carries. |
| 131–142 | 12 | — | 0 | 0 | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | test · The reference interface font size is the setting the dialog's constants were tuned at, so a scaled |
| 144–163 | 20 | — | 0 | 2 | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | test · It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively. |
| 165–168 | 4 | — | 0 | 0 | `short_inline_title_name_never_scrolls` | test |
| 170–198 | 29 | — | 0 | 0 | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | test · A rename lane uses the width it actually painted, and only falls back while no frame has |
| 200–216 | 17 | — | 0 | 0 | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | test · The measured lane and the estimate disagree in exactly the direction the report described: |
| 218–248 | 31 | — | 0 | 0 | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | test · A single-line field's selection highlight falls in exactly one half of the caret split, and |
| 250–283 | 34 | — | 0 | 1 | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | test · An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle* |
| 285–307 | 23 | — | 0 | 0 | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | test · Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on |
| 309–319 | 11 | — | 0 | 0 | `rename_target_preserves_file_extension_but_not_folder_suffixes` | test |
| 321–343 | 23 | — | 0 | 0 | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | test |
| 345–390 | 46 | — | 0 | 0 | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | test |
| 392–403 | 12 | — | 0 | 0 | `a_flat_preview_collapses_line_breaks_to_single_spaces` | test · The two-line flat row's preview is one line: line breaks become single spaces, and a run of |
| 405–430 | 26 | — | 0 | 0 | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | test · The preview is capped by *characters*, and a cut always shows as a trailing ellipsis. |
| 432–451 | 20 | — | 0 | 0 | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | test · The warm preview window is anchored on the scroll top and clamped to the row count at both |

<a id="f5-types"></a>

### Types

_No type definitions._

<a id="f5-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f5-mods"></a>

### Modules

_No modules._

<a id="f5-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f5-tests"></a>

### Tests

21 test item(s) over 428 lines (94.9%) in 0 test module(s).

| Lines | Len | Module | Test | Flags | Doc |
| --- | ---: | --- | --- | --- | --- |
| 4–11 | 8 | — | `long_tree_rename_scroll_keeps_caret_inside_viewport` | — | — |
| 13–28 | 16 | — | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | — | The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted |
| 30–48 | 19 | — | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — | The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio |
| 50–68 | 19 | — | `paused_read_aloud_position_is_frozen_at_the_pause` | — | Pausing must freeze the in-chunk position rather than let it keep growing with wall time. |
| 70–92 | 23 | — | `a_wrap_boundary_byte_opens_the_row_below_it` | — | The band's row is the row the character is *painted* on, and a wrap boundary byte is painted |
| 94–105 | 12 | — | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | — | The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source |
| 107–129 | 23 | — | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | — | A length that has to hold a line of text must carry the same factor that text carries. |
| 131–142 | 12 | — | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | — | The reference interface font size is the setting the dialog's constants were tuned at, so a scaled |
| 144–163 | 20 | — | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | — | It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively. |
| 165–168 | 4 | — | `short_inline_title_name_never_scrolls` | — | — |
| 170–198 | 29 | — | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | — | A rename lane uses the width it actually painted, and only falls back while no frame has |
| 200–216 | 17 | — | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | — | The measured lane and the estimate disagree in exactly the direction the report described: |
| 218–248 | 31 | — | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | — | A single-line field's selection highlight falls in exactly one half of the caret split, and |
| 250–283 | 34 | — | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | — | An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle* |
| 285–307 | 23 | — | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | — | Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on |
| 309–319 | 11 | — | `rename_target_preserves_file_extension_but_not_folder_suffixes` | — | — |
| 321–343 | 23 | — | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | — | — |
| 345–390 | 46 | — | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | — | — |
| 392–403 | 12 | — | `a_flat_preview_collapses_line_breaks_to_single_spaces` | — | The two-line flat row's preview is one line: line breaks become single spaces, and a run of |
| 405–430 | 26 | — | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | — | The preview is capped by *characters*, and a cut always shows as a trailing ellipsis. |
| 432–451 | 20 | — | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | — | The warm preview window is anchored on the scroll top and clamped to the row count at both |

<a id="f5-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 345–390 | 46 | — | — | 0 | 0 | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | — |
| 250–283 | 34 | — | — | 0 | 1 | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | — |
| 218–248 | 31 | — | — | 0 | 0 | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | — |
| 170–198 | 29 | — | — | 0 | 0 | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | — |
| 405–430 | 26 | — | — | 0 | 0 | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | — |
| 70–92 | 23 | — | — | 0 | 0 | `a_wrap_boundary_byte_opens_the_row_below_it` | — |
| 107–129 | 23 | — | — | 2 | 2 | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | — |
| 285–307 | 23 | — | — | 0 | 0 | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | — |
| 321–343 | 23 | — | — | 0 | 0 | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | — |
| 144–163 | 20 | — | — | 0 | 2 | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | — |
| 432–451 | 20 | — | — | 0 | 0 | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | — |
| 30–48 | 19 | — | — | 0 | 0 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — |
| 50–68 | 19 | — | — | 0 | 0 | `paused_read_aloud_position_is_frozen_at_the_pause` | — |
| 200–216 | 17 | — | — | 0 | 0 | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | — |
| 13–28 | 16 | — | — | 0 | 0 | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | — |
| 94–105 | 12 | — | — | 0 | 0 | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | — |
| 131–142 | 12 | — | — | 0 | 0 | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | — |
| 392–403 | 12 | — | — | 0 | 0 | `a_flat_preview_collapses_line_breaks_to_single_spaces` | — |
| 309–319 | 11 | — | — | 0 | 0 | `rename_target_preserves_file_extension_but_not_folder_suffixes` | — |
| 4–11 | 8 | — | — | 0 | 0 | `long_tree_rename_scroll_keeps_caret_inside_viewport` | — |
| 165–168 | 4 | — | — | 0 | 0 | `short_inline_title_name_never_scrolls` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 107–129 | 23 | 2 | 2 | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | — |
| 144–163 | 20 | 2 | 0 | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | — |
| 250–283 | 34 | 1 | 0 | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | — |
| 345–390 | 46 | 0 | 0 | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | — |
| 218–248 | 31 | 0 | 0 | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | — |
| 170–198 | 29 | 0 | 0 | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | — |
| 405–430 | 26 | 0 | 0 | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | — |
| 70–92 | 23 | 0 | 0 | `a_wrap_boundary_byte_opens_the_row_below_it` | — |
| 285–307 | 23 | 0 | 0 | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | — |
| 321–343 | 23 | 0 | 0 | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | — |
| 432–451 | 20 | 0 | 0 | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | — |
| 30–48 | 19 | 0 | 0 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — |
| 50–68 | 19 | 0 | 0 | `paused_read_aloud_position_is_frozen_at_the_pause` | — |
| 200–216 | 17 | 0 | 0 | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | — |
| 13–28 | 16 | 0 | 0 | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | — |
| 94–105 | 12 | 0 | 0 | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | — |
| 131–142 | 12 | 0 | 0 | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | — |
| 392–403 | 12 | 0 | 0 | `a_flat_preview_collapses_line_breaks_to_single_spaces` | — |
| 309–319 | 11 | 0 | 0 | `rename_target_preserves_file_extension_but_not_folder_suffixes` | — |
| 4–11 | 8 | 0 | 0 | `long_tree_rename_scroll_keeps_caret_inside_viewport` | — |
| 165–168 | 4 | 0 | 0 | `short_inline_title_name_never_scrolls` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 107–129 | 23 | 2 | 3 | 2 | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | — |
| 345–390 | 46 | 0 | 1 | 0 | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | — |
| 250–283 | 34 | 0 | 1 | 1 | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | — |
| 218–248 | 31 | 0 | 1 | 0 | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | — |
| 170–198 | 29 | 0 | 1 | 0 | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | — |
| 405–430 | 26 | 0 | 1 | 0 | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | — |
| 70–92 | 23 | 0 | 1 | 0 | `a_wrap_boundary_byte_opens_the_row_below_it` | — |
| 285–307 | 23 | 0 | 1 | 0 | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | — |
| 321–343 | 23 | 0 | 1 | 0 | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | — |
| 144–163 | 20 | 0 | 1 | 2 | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | — |
| 432–451 | 20 | 0 | 1 | 0 | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | — |
| 30–48 | 19 | 0 | 1 | 0 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — |
| 50–68 | 19 | 0 | 1 | 0 | `paused_read_aloud_position_is_frozen_at_the_pause` | — |
| 200–216 | 17 | 0 | 1 | 0 | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | — |
| 13–28 | 16 | 0 | 1 | 0 | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | — |
| 94–105 | 12 | 0 | 1 | 0 | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | — |
| 131–142 | 12 | 0 | 1 | 0 | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | — |
| 392–403 | 12 | 0 | 1 | 0 | `a_flat_preview_collapses_line_breaks_to_single_spaces` | — |
| 309–319 | 11 | 0 | 1 | 0 | `rename_target_preserves_file_extension_but_not_folder_suffixes` | — |
| 4–11 | 8 | 0 | 1 | 0 | `long_tree_rename_scroll_keeps_caret_inside_viewport` | — |
| 165–168 | 4 | 0 | 1 | 0 | `short_inline_title_name_never_scrolls` | — |

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 30–48 | 19 | 1 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — |

<a id="f5-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

21 node(s), 0 resolved edge(s). 10 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 21 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `long_tree_rename_scroll_keeps_caret_inside_viewport` | fn | 4–11 | — | — |
| `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | fn | 13–28 | — | — |
| `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | fn | 30–48 | — | — |
| `paused_read_aloud_position_is_frozen_at_the_pause` | fn | 50–68 | — | — |
| `a_wrap_boundary_byte_opens_the_row_below_it` | fn | 70–92 | — | — |
| `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | fn | 94–105 | — | — |
| `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | fn | 107–129 | — | — |
| `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | fn | 131–142 | — | — |
| `a_scaled_length_grows_with_the_font_size_and_the_zoom` | fn | 144–163 | — | — |
| `short_inline_title_name_never_scrolls` | fn | 165–168 | — | — |
| `a_rename_lane_prefers_its_measured_width_over_its_estimate` | fn | 170–198 | — | — |
| `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | fn | 200–216 | — | — |
| `a_selection_highlight_falls_in_one_half_of_the_caret_split` | fn | 218–248 | — | — |
| `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | fn | 250–283 | — | — |
| `editor_fullscreen_remembers_whether_read_aloud_was_visible` | fn | 285–307 | — | — |
| `rename_target_preserves_file_extension_but_not_folder_suffixes` | fn | 309–319 | — | — |
| `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | fn | 321–343 | — | — |
| `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | fn | 345–390 | — | — |
| `a_flat_preview_collapses_line_breaks_to_single_spaces` | fn | 392–403 | — | — |
| `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | fn | 405–430 | — | — |
| `a_flat_preview_window_is_clamped_to_the_rows_it_has` | fn | 432–451 | — | — |

</details>

<a id="f5-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f5-docs"></a>

### Documentation coverage

16 / 21 (76.2%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 21 | 16 | 76.2% | 49 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f5-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f5-imports"></a>

### Imports

2 `use` declaration(s) expanding to 2 imported path(s), from 2 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `inkvault_core` | external | 1 | 2–2 |
| `super` | internal | 1 | 1–1 |

<details><summary>Every imported path</summary>

**`inkvault_core`** — external

- L2 — `inkvault_core::vault::model::FileObservation`

**`super`** — internal

- L1 — `super::*`

</details>

<a id="f5-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

83 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 83 are inside tests, 0 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 6 | `assert_eq!` | test | `long_tree_rename_scroll_keeps_caret_inside_viewport` |
| 7 | `assert_eq!` | test | `long_tree_rename_scroll_keeps_caret_inside_viewport` |
| 9 | `assert!` | test | `long_tree_rename_scroll_keeps_caret_inside_viewport` |
| 10 | `assert!` | test | `long_tree_rename_scroll_keeps_caret_inside_viewport` |
| 21 | `assert_eq!` | test | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` |
| 24 | `assert_eq!` | test | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` |
| 27 | `assert_eq!` | test | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` |
| 38 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 39 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 42 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 44 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 45 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 47 | `assert_eq!` | test | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` |
| 56 | `assert_eq!` | test | `paused_read_aloud_position_is_frozen_at_the_pause` |
| 62 | `assert_eq!` | test | `paused_read_aloud_position_is_frozen_at_the_pause` |
| 64 | `assert_eq!` | test | `paused_read_aloud_position_is_frozen_at_the_pause` |
| 80 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 81 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 83 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 84 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 85 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 86 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 89 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 91 | `assert_eq!` | test | `a_wrap_boundary_byte_opens_the_row_below_it` |
| 102 | `assert_eq!` | test | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` |
| 103 | `assert_eq!` | test | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` |
| 104 | `assert_eq!` | test | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` |
| 122 | `assert_eq!` | test | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` |
| 140 | `assert_eq!` | test | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` |
| 141 | `assert_eq!` | test | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` |
| 158 | `assert!` | test | `a_scaled_length_grows_with_the_font_size_and_the_zoom` |
| 160 | `assert_eq!` | test | `a_scaled_length_grows_with_the_font_size_and_the_zoom` |
| 162 | `assert!` | test | `a_scaled_length_grows_with_the_font_size_and_the_zoom` |
| 167 | `assert_eq!` | test | `short_inline_title_name_never_scrolls` |
| 183 | `assert_eq!` | test | `a_rename_lane_prefers_its_measured_width_over_its_estimate` |
| 185 | `assert_eq!` | test | `a_rename_lane_prefers_its_measured_width_over_its_estimate` |
| 194 | `assert_eq!` | test | `a_rename_lane_prefers_its_measured_width_over_its_estimate` |
| 196 | `assert_eq!` | test | `a_rename_lane_prefers_its_measured_width_over_its_estimate` |
| 197 | `assert_eq!` | test | `a_rename_lane_prefers_its_measured_width_over_its_estimate` |
| 210 | `assert!` | test | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` |

_Showing 40 of 83 — raise `--max-rows` for the rest._

<a id="f5-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 23 | 5.1% |
| Comment | 98 | 21.7% |
| Code | 330 | 73.2% |
| Total | 451 | 100% |

- Inside a top-level item (attributes and doc comments included): **430** (95.3%)
- Outside every top-level item: **21** — 21 blank, 0 comment, 0 code

<a id="f5-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **The tests are more than half the file** (428 of 451 lines, 21 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

2. **21 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

3. **1 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

4. **83 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f5-index"></a>

### Index A–Z

Every item, alphabetically. 23 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `a_flat_preview_collapses_line_breaks_to_single_spaces` | fn | 392–403 | 12 | — | — |
| `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | fn | 405–430 | 26 | — | — |
| `a_flat_preview_window_is_clamped_to_the_rows_it_has` | fn | 432–451 | 20 | — | — |
| `a_rename_lane_prefers_its_measured_width_over_its_estimate` | fn | 170–198 | 29 | — | — |
| `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | fn | 107–129 | 23 | — | — |
| `a_scaled_length_grows_with_the_font_size_and_the_zoom` | fn | 144–163 | 20 | — | — |
| `a_scaled_length_is_its_nominal_value_at_the_reference_font_…` | fn | 131–142 | 12 | — | — |
| `a_selection_highlight_falls_in_one_half_of_the_caret_split` | fn | 218–248 | 31 | — | — |
| `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | fn | 250–283 | 34 | — | — |
| `a_wrap_boundary_byte_opens_the_row_below_it` | fn | 70–92 | 23 | — | — |
| `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | fn | 200–216 | 17 | — | — |
| `editor_fullscreen_remembers_whether_read_aloud_was_visible` | fn | 285–307 | 23 | — | — |
| `inkvault_core::vault::model::FileObservation` | use | 2–2 | 1 | — | `inkvault_core::vault::model` |
| `inline_title_rename_scroll_keeps_the_caret_inside_the_clipp…` | fn | 13–28 | 16 | — | — |
| `long_tree_rename_scroll_keeps_caret_inside_viewport` | fn | 4–11 | 8 | — | — |
| `paused_read_aloud_position_is_frozen_at_the_pause` | fn | 50–68 | 19 | — | — |
| `rename_target_preserves_file_extension_but_not_folder_suffi…` | fn | 309–319 | 11 | — | — |
| `same_numeric_tree_version_does_not_reuse_projection_for_a_n…` | fn | 345–390 | 46 | — | — |
| `short_inline_title_name_never_scrolls` | fn | 165–168 | 4 | — | — |
| `spoken_estimate_ignores_the_markup_the_synthesizer_never_se…` | fn | 94–105 | 12 | — | — |
| `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_cha…` | fn | 30–48 | 19 | — | — |
| `super::*` | use | 1–1 | 1 | — | `super` |
| `watcher_echo_is_only_recognized_for_matching_delete_create_…` | fn | 321–343 | 23 | — | — |

</details>

<a id="f5-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/iteration27_rename_tests.rs` -o `crates/app/src/ui/window/iteration27_rename_tests.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f6"></a>

## File 7 — `crates/app/src/ui/window/iteration33_table_layout_tests.rs`

<a id="f6-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 164 |
| Bytes | 7163 (7.0 KiB) |
| Top-level items | 9 |
| Items (nested included) | 9 |
| Functions & methods | 8 |
| Free functions | 8 — 8 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 6 in 0 test module(s) |
| Doc coverage | 1 / 8 (12.5%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 27 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `table_column_metrics_are_cached_per_table_and_typography` — 34 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f6-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 8 | 155 | 94.5% |
| use | 1 | 1 | 0.6% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 8 — `&self` 0, `&mut self` 0, `self` 0, no receiver 8, `async` 0
- **Visibility**: 0 `pub`, 0 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 9 private
- **Tests**: 6 covering 142 lines (86.6%) of the file
- **Documentation**: 1 / 8 (12.5%) of documentable items

<a id="f6-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  use           —            super::*                                                         
     3–5            3  fn            —            close                                                            
     7–16          10  fn            —            chrome                                                           
    18–35          18  fn            —            table_row_box_widths_fill_the_readable_column_exactly            
    37–54          18  fn            —            table_row_box_widths_never_squeeze_text_below_min_content        
    56–79          24  fn            —            table_row_box_widths_keep_the_columns_in_proportion              
    81–101         21  fn            —            table_row_box_widths_degrade_honestly_when_nothing_fits          
   103–129         27  fn            —            table_cells_wrap_and_align_on_the_text_instead_of_the_block      
   131–164         34  fn            —            table_column_metrics_are_cached_per_table_and_typography         
```

<a id="f6-impls"></a>

### Impls

_No impl blocks._

<a id="f6-traits"></a>

### Traits

_No trait definitions._

<a id="f6-fns"></a>

### Free functions

8 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 3–5 | 3 | — | 0 | 0 | `close` | — |
| 7–16 | 10 | — | 1 | 2 | `chrome` | The chrome a cell adds around its text, which is what the width arithmetic has to account |
| 18–35 | 18 | — | 1 | 1 | `table_row_box_widths_fill_the_readable_column_exactly` | test |
| 37–54 | 18 | — | 2 | 2 | `table_row_box_widths_never_squeeze_text_below_min_content` | test |
| 56–79 | 24 | — | 0 | 0 | `table_row_box_widths_keep_the_columns_in_proportion` | test |
| 81–101 | 21 | — | 0 | 0 | `table_row_box_widths_degrade_honestly_when_nothing_fits` | test |
| 103–129 | 27 | — | 0 | 0 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | test |
| 131–164 | 34 | — | 0 | 0 | `table_column_metrics_are_cached_per_table_and_typography` | test |

<a id="f6-types"></a>

### Types

_No type definitions._

<a id="f6-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f6-mods"></a>

### Modules

_No modules._

<a id="f6-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f6-tests"></a>

### Tests

6 test item(s) over 142 lines (86.6%) in 0 test module(s).

| Lines | Len | Module | Test | Flags | Doc |
| --- | ---: | --- | --- | --- | --- |
| 18–35 | 18 | — | `table_row_box_widths_fill_the_readable_column_exactly` | — | — |
| 37–54 | 18 | — | `table_row_box_widths_never_squeeze_text_below_min_content` | — | — |
| 56–79 | 24 | — | `table_row_box_widths_keep_the_columns_in_proportion` | — | — |
| 81–101 | 21 | — | `table_row_box_widths_degrade_honestly_when_nothing_fits` | — | — |
| 103–129 | 27 | — | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — | — |
| 131–164 | 34 | — | `table_column_metrics_are_cached_per_table_and_typography` | — | — |

<a id="f6-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 131–164 | 34 | — | — | 0 | 0 | `table_column_metrics_are_cached_per_table_and_typography` | — |
| 103–129 | 27 | — | — | 0 | 0 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — |
| 56–79 | 24 | — | — | 0 | 0 | `table_row_box_widths_keep_the_columns_in_proportion` | — |
| 81–101 | 21 | — | — | 0 | 0 | `table_row_box_widths_degrade_honestly_when_nothing_fits` | — |
| 18–35 | 18 | — | — | 1 | 1 | `table_row_box_widths_fill_the_readable_column_exactly` | — |
| 37–54 | 18 | — | — | 2 | 2 | `table_row_box_widths_never_squeeze_text_below_min_content` | — |
| 7–16 | 10 | — | — | 1 | 2 | `chrome` | — |
| 3–5 | 3 | — | — | 0 | 0 | `close` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 37–54 | 18 | 2 | 2 | `table_row_box_widths_never_squeeze_text_below_min_content` | — |
| 7–16 | 10 | 2 | 1 | `chrome` | — |
| 18–35 | 18 | 1 | 1 | `table_row_box_widths_fill_the_readable_column_exactly` | — |
| 131–164 | 34 | 0 | 0 | `table_column_metrics_are_cached_per_table_and_typography` | — |
| 103–129 | 27 | 0 | 0 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — |
| 56–79 | 24 | 0 | 0 | `table_row_box_widths_keep_the_columns_in_proportion` | — |
| 81–101 | 21 | 0 | 0 | `table_row_box_widths_degrade_honestly_when_nothing_fits` | — |
| 3–5 | 3 | 0 | 0 | `close` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 37–54 | 18 | 2 | 3 | 2 | `table_row_box_widths_never_squeeze_text_below_min_content` | — |
| 18–35 | 18 | 1 | 2 | 1 | `table_row_box_widths_fill_the_readable_column_exactly` | — |
| 7–16 | 10 | 1 | 2 | 2 | `chrome` | — |
| 131–164 | 34 | 0 | 1 | 0 | `table_column_metrics_are_cached_per_table_and_typography` | — |
| 103–129 | 27 | 0 | 1 | 0 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — |
| 56–79 | 24 | 0 | 1 | 0 | `table_row_box_widths_keep_the_columns_in_proportion` | — |
| 81–101 | 21 | 0 | 1 | 0 | `table_row_box_widths_degrade_honestly_when_nothing_fits` | — |
| 3–5 | 3 | 0 | 1 | 0 | `close` | — |

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 103–129 | 27 | 2 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — |
| 131–164 | 34 | 1 | `table_column_metrics_are_cached_per_table_and_typography` | — |

<a id="f6-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

8 node(s), 1 resolved edge(s). 9 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 6 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `close` | fn | 3–5 | — | — |
| `table_row_box_widths_fill_the_readable_column_exactly` | fn | 18–35 | — | — |
| `table_row_box_widths_keep_the_columns_in_proportion` | fn | 56–79 | — | — |
| `table_row_box_widths_degrade_honestly_when_nothing_fits` | fn | 81–101 | — | — |
| `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | fn | 103–129 | — | — |
| `table_column_metrics_are_cached_per_table_and_typography` | fn | 131–164 | — | — |

</details>

<a id="f6-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f6-docs"></a>

### Documentation coverage

1 / 8 (12.5%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 8 | 1 | 12.5% | 2 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f6-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f6-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 1–1 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L1 — `super::*`

</details>

<a id="f6-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

27 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 27 are inside tests, 0 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 27 | `assert_eq!` | test | `table_row_box_widths_fill_the_readable_column_exactly` |
| 29 | `assert!` | test | `table_row_box_widths_fill_the_readable_column_exactly` |
| 48 | `assert!` | test | `table_row_box_widths_never_squeeze_text_below_min_content` |
| 64 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 65 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 66 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 70 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 74 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 75 | `assert!` | test | `table_row_box_widths_keep_the_columns_in_proportion` |
| 92 | `assert!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 93 | `assert!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 94 | `assert!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 97 | `assert!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 99 | `assert_eq!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 100 | `assert!` | test | `table_row_box_widths_degrade_honestly_when_nothing_fits` |
| 120 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 121 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 122 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 123 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 124 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 126 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 127 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 128 | `assert!` | test | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 149 | `assert!` | test | `table_column_metrics_are_cached_per_table_and_typography` |
| 159 | `assert!` | test | `table_column_metrics_are_cached_per_table_and_typography` |
| 161 | `assert!` | test | `table_column_metrics_are_cached_per_table_and_typography` |
| 163 | `assert!` | test | `table_column_metrics_are_cached_per_table_and_typography` |

<a id="f6-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 8 | 4.9% |
| Comment | 28 | 17.1% |
| Code | 128 | 78.0% |
| Total | 164 | 100% |

- Inside a top-level item (attributes and doc comments included): **156** (95.1%)
- Outside every top-level item: **8** — 8 blank, 0 comment, 0 code

<a id="f6-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **The tests are more than half the file** (142 of 164 lines, 6 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

2. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

3. **3 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

4. **27 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f6-index"></a>

### Index A–Z

Every item, alphabetically. 9 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `chrome` | fn | 7–16 | 10 | — | — |
| `close` | fn | 3–5 | 3 | — | — |
| `super::*` | use | 1–1 | 1 | — | `super` |
| `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | fn | 103–129 | 27 | — | — |
| `table_column_metrics_are_cached_per_table_and_typography` | fn | 131–164 | 34 | — | — |
| `table_row_box_widths_degrade_honestly_when_nothing_fits` | fn | 81–101 | 21 | — | — |
| `table_row_box_widths_fill_the_readable_column_exactly` | fn | 18–35 | 18 | — | — |
| `table_row_box_widths_keep_the_columns_in_proportion` | fn | 56–79 | 24 | — | — |
| `table_row_box_widths_never_squeeze_text_below_min_content` | fn | 37–54 | 18 | — | — |

</details>

<a id="f6-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/iteration33_table_layout_tests.rs` -o `crates/app/src/ui/window/iteration33_table_layout_tests.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f7"></a>

## File 8 — `crates/app/src/ui/window/landing.rs`

<a id="f7-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 678 |
| Bytes | 27457 (26.8 KiB) |
| Top-level items | 9 |
| Items (nested included) | 23 |
| Functions & methods | 14 |
| Free functions | 0 — 0 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 1 |
| Types | 2 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 18 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl LandingWindow` — 437 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl LandingWindow` | impl | 24–460 | 437 | 64.5% | 13 items |
| `impl Render for LandingWindow` | trait impl | 462–678 | 217 | 32.0% | 1 items |
| `LandingWindow` | struct | 14–22 | 9 | 1.3% | 7 members |
| `VaultManagerMenuState` | struct | 8–12 | 5 | 0.7% | 2 members |

<a id="f7-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| method | 14 | 638 | 94.1% |
| struct | 2 | 14 | 2.1% |
| impl | 1 | 437 | 64.5% |
| trait impl | 1 | 217 | 32.0% |
| use | 1 | 1 | 0.1% |
| module attr | 4 | 4 | 0.6% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 14 — `&self` 2, `&mut self` 8, `self` 0, no receiver 4, `async` 0
- **Visibility**: 4 `pub`, 0 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 19 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 18 (0.0%) of documentable items

<a id="f7-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! The landing window — the first screen, the vault manager an… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Split out of `window.rs` in iteration 68. The code is moved… 
     4–4            1  module attr   —            //! helpers it already used when it lived in the parent module.  
     6–6            1  use           —            super::*                                                         
     8–12           5  struct        —            VaultManagerMenuState                                            
    14–22           9  struct        pub          LandingWindow                                                    
    24–460        437  impl          —            impl LandingWindow                                               → [impl](#f7-at-24)
   462–678        217  trait impl    —            impl Render for LandingWindow                                    → [impl](#f7-at-462)
```

<a id="f7-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl LandingWindow`](#f7-at-24) | impl | 24–460 | 437 | 64.5% | 13 | 13 |
| [`impl Render for LandingWindow`](#f7-at-462) | trait impl | 462–678 | 217 | 32.0% | 1 | 1 |

<a id="f7-at-24"></a>

#### `impl LandingWindow` — lines 24–460 · 437 lines · 13 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 25–39 | 15 | pub | — | 0 | 2 | `new` | — |
| 41–60 | 20 | pub | — | 0 | 2 | `for_vault_manager` | — |
| 62–81 | 20 | pub | — | 0 | 2 | `with_error` | — |
| 83–142 | 60 | — | &mut self | 5 | 7 | `open_path` | 1 await |
| 144–155 | 12 | — | &mut self | 1 | 4 | `open_vault` | 1 await |
| 157–170 | 14 | — | &mut self | 2 | 2 | `open_system_external_vault` | — |
| 172–183 | 12 | — | &mut self | 0 | 4 | `open_path_in_new_window` | — |
| 185–201 | 17 | — | &mut self | 2 | 3 | `remove_recent_vault` | — |
| 203–280 | 78 | — | &self | 1 | 3 | `render_vault_manager_context_menu` | — |
| 282–286 | 5 | — | &mut self | 0 | 0 | `show_sync_mock` | — |
| 288–292 | 5 | — | &mut self | 0 | 0 | `show_language_mock` | — |
| 294–397 | 104 | — | &self | 2 | 5 | `render_recent_vaults` | — |
| 399–459 | 61 | — | — | 1 | 2 | `landing_action_row` | — |

<a id="f7-at-462"></a>

#### `impl Render for LandingWindow` — lines 462–678 · 217 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 463–677 | 215 | — | &mut self | 0 | 2 | `render` | — |

<a id="f7-traits"></a>

### Traits

_No trait definitions._

<a id="f7-fns"></a>

### Free functions

_No free functions._

<a id="f7-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 8–12 | 5 | — | struct | `VaultManagerMenuState` | 2 | Clone, Debug | — |
| 14–22 | 9 | pub | struct | `LandingWindow` | 7 | — | — |

<a id="f7-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `VaultManagerMenuState` struct | field | `path` | `std::path::PathBuf` | 10 | — | — |
| `VaultManagerMenuState` struct | field | `position` | `Point<Pixels>` | 11 | — | — |
| `LandingWindow` struct | field | `settings` | `AppSettings` | 15 | — | — |
| `LandingWindow` struct | field | `diagnostics` | `bool` | 16 | — | — |
| `LandingWindow` struct | field | `error` | `Option<String>` | 17 | — | — |
| `LandingWindow` struct | field | `landing_notice` | `Option<String>` | 18 | — | — |
| `LandingWindow` struct | field | `target_workspace` | `Option<AnyWindowHandle>` | 19 | — | — |
| `LandingWindow` struct | field | `vault_manager_menu` | `Option<VaultManagerMenuState>` | 20 | — | — |
| `LandingWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 21 | — | — |

<a id="f7-mods"></a>

### Modules

_No modules._

<a id="f7-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f7-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f7-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 463–677 | 215 | — | &mut self | 0 | 2 | `render` | `impl Render for LandingWindow` |
| 294–397 | 104 | — | &self | 2 | 5 | `render_recent_vaults` | `impl LandingWindow` |
| 203–280 | 78 | — | &self | 1 | 3 | `render_vault_manager_context_menu` | `impl LandingWindow` |
| 399–459 | 61 | — | — | 1 | 2 | `landing_action_row` | `impl LandingWindow` |
| 83–142 | 60 | — | &mut self | 5 | 7 | `open_path` | `impl LandingWindow` |
| 41–60 | 20 | pub | — | 0 | 2 | `for_vault_manager` | `impl LandingWindow` |
| 62–81 | 20 | pub | — | 0 | 2 | `with_error` | `impl LandingWindow` |
| 185–201 | 17 | — | &mut self | 2 | 3 | `remove_recent_vault` | `impl LandingWindow` |
| 25–39 | 15 | pub | — | 0 | 2 | `new` | `impl LandingWindow` |
| 157–170 | 14 | — | &mut self | 2 | 2 | `open_system_external_vault` | `impl LandingWindow` |
| 144–155 | 12 | — | &mut self | 1 | 4 | `open_vault` | `impl LandingWindow` |
| 172–183 | 12 | — | &mut self | 0 | 4 | `open_path_in_new_window` | `impl LandingWindow` |
| 282–286 | 5 | — | &mut self | 0 | 0 | `show_sync_mock` | `impl LandingWindow` |
| 288–292 | 5 | — | &mut self | 0 | 0 | `show_language_mock` | `impl LandingWindow` |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 83–142 | 60 | 7 | 5 | `open_path` | `impl LandingWindow` |
| 294–397 | 104 | 5 | 2 | `render_recent_vaults` | `impl LandingWindow` |
| 144–155 | 12 | 4 | 1 | `open_vault` | `impl LandingWindow` |
| 172–183 | 12 | 4 | 0 | `open_path_in_new_window` | `impl LandingWindow` |
| 203–280 | 78 | 3 | 1 | `render_vault_manager_context_menu` | `impl LandingWindow` |
| 185–201 | 17 | 3 | 2 | `remove_recent_vault` | `impl LandingWindow` |
| 463–677 | 215 | 2 | 0 | `render` | `impl Render for LandingWindow` |
| 399–459 | 61 | 2 | 1 | `landing_action_row` | `impl LandingWindow` |
| 41–60 | 20 | 2 | 0 | `for_vault_manager` | `impl LandingWindow` |
| 62–81 | 20 | 2 | 0 | `with_error` | `impl LandingWindow` |
| 25–39 | 15 | 2 | 0 | `new` | `impl LandingWindow` |
| 157–170 | 14 | 2 | 2 | `open_system_external_vault` | `impl LandingWindow` |
| 282–286 | 5 | 0 | 0 | `show_sync_mock` | `impl LandingWindow` |
| 288–292 | 5 | 0 | 0 | `show_language_mock` | `impl LandingWindow` |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 83–142 | 60 | 5 | 6 | 7 | `open_path` | `impl LandingWindow` |
| 294–397 | 104 | 2 | 3 | 5 | `render_recent_vaults` | `impl LandingWindow` |
| 185–201 | 17 | 2 | 3 | 3 | `remove_recent_vault` | `impl LandingWindow` |
| 157–170 | 14 | 2 | 3 | 2 | `open_system_external_vault` | `impl LandingWindow` |
| 203–280 | 78 | 1 | 2 | 3 | `render_vault_manager_context_menu` | `impl LandingWindow` |
| 399–459 | 61 | 1 | 2 | 2 | `landing_action_row` | `impl LandingWindow` |
| 144–155 | 12 | 1 | 2 | 4 | `open_vault` | `impl LandingWindow` |
| 463–677 | 215 | 0 | 1 | 2 | `render` | `impl Render for LandingWindow` |
| 41–60 | 20 | 0 | 1 | 2 | `for_vault_manager` | `impl LandingWindow` |
| 62–81 | 20 | 0 | 1 | 2 | `with_error` | `impl LandingWindow` |
| 25–39 | 15 | 0 | 1 | 2 | `new` | `impl LandingWindow` |
| 172–183 | 12 | 0 | 1 | 4 | `open_path_in_new_window` | `impl LandingWindow` |
| 282–286 | 5 | 0 | 1 | 0 | `show_sync_mock` | `impl LandingWindow` |
| 288–292 | 5 | 0 | 1 | 0 | `show_language_mock` | `impl LandingWindow` |

<a id="f7-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

14 node(s), 7 resolved edge(s). 208 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 8 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `for_vault_manager` | method | 41–60 | pub | `impl LandingWindow` |
| `with_error` | method | 62–81 | pub | `impl LandingWindow` |
| `open_vault` | method | 144–155 | — | `impl LandingWindow` |
| `open_path_in_new_window` | method | 172–183 | — | `impl LandingWindow` |
| `remove_recent_vault` | method | 185–201 | — | `impl LandingWindow` |
| `show_sync_mock` | method | 282–286 | — | `impl LandingWindow` |
| `show_language_mock` | method | 288–292 | — | `impl LandingWindow` |
| `landing_action_row` | method | 399–459 | — | `impl LandingWindow` |

</details>

<a id="f7-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f7-docs"></a>

### Documentation coverage

0 / 18 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| method | 14 | 0 | 0.0% | 0 |
| struct | 2 | 0 | 0.0% | 0 |
| impl | 1 | 0 | 0.0% | 0 |
| trait impl | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 4 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 14–22 | pub | struct | `LandingWindow` | — |
| 25–39 | pub | method | `new` | `impl LandingWindow` |
| 41–60 | pub | method | `for_vault_manager` | `impl LandingWindow` |
| 62–81 | pub | method | `with_error` | `impl LandingWindow` |

<a id="f7-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 14–22 | struct | `LandingWindow` | `struct LandingWindow` | — |
| 25–39 | method | `new` | `pub fn new(settings: AppSettings, diagnostics: bool, window: &Window) -> Self` | — |
| 41–60 | method | `for_vault_manager` | `pub fn for_vault_manager(settings: AppSettings, diagnostics: bool, target_workspace: AnyWindowHandle, window: &Window)…` | — |
| 62–81 | method | `with_error` | `pub fn with_error(settings: AppSettings, diagnostics: bool, error: String, window: &Window) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f7-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f7-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f7-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 20 | 2.9% |
| Comment | 4 | 0.6% |
| Code | 654 | 96.5% |
| Total | 678 | 100% |

- Inside a top-level item (attributes and doc comments included): **673** (99.3%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f7-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`impl Render for LandingWindow::render` is 215 lines** (463–677) with 0 branches. Long and branchy: the body is doing several jobs at once.

2. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

3. **4 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f7-docs)

4. **`impl LandingWindow::open_path` nests 7 deep** (83–142). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

5. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f7-index"></a>

### Index A–Z

Every item, alphabetically. 23 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Split out of `window.rs` in iteration 68. The code is m…`` | module attr | 3–3 | 1 | — | ``//! Split out of `window.rs` in iteration 68. The code is moved verbatim; `use super`` |
| `//! The landing window — the first screen, the vault manage…` | module attr | 1–1 | 1 | — | — |
| `//! helpers it already used when it lived in the parent mod…` | module attr | 4–4 | 1 | — | — |
| `LandingWindow` | struct | 14–22 | 9 | pub | — |
| `VaultManagerMenuState` | struct | 8–12 | 5 | — | — |
| `for_vault_manager` | method | 41–60 | 20 | pub | `impl LandingWindow` |
| `impl LandingWindow` | impl | 24–460 | 437 | — | — |
| `impl Render for LandingWindow` | trait impl | 462–678 | 217 | — | — |
| `landing_action_row` | method | 399–459 | 61 | — | `impl LandingWindow` |
| `new` | method | 25–39 | 15 | pub | `impl LandingWindow` |
| `open_path` | method | 83–142 | 60 | — | `impl LandingWindow` |
| `open_path_in_new_window` | method | 172–183 | 12 | — | `impl LandingWindow` |
| `open_system_external_vault` | method | 157–170 | 14 | — | `impl LandingWindow` |
| `open_vault` | method | 144–155 | 12 | — | `impl LandingWindow` |
| `remove_recent_vault` | method | 185–201 | 17 | — | `impl LandingWindow` |
| `render` | method | 463–677 | 215 | — | `impl Render for LandingWindow` |
| `render_recent_vaults` | method | 294–397 | 104 | — | `impl LandingWindow` |
| `render_vault_manager_context_menu` | method | 203–280 | 78 | — | `impl LandingWindow` |
| `show_language_mock` | method | 288–292 | 5 | — | `impl LandingWindow` |
| `show_sync_mock` | method | 282–286 | 5 | — | `impl LandingWindow` |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `with_error` | method | 62–81 | 20 | pub | `impl LandingWindow` |

</details>

<a id="f7-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/landing.rs` -o `crates/app/src/ui/window/landing.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f8"></a>

## File 9 — `crates/app/src/ui/window/mod.rs`

<a id="f8-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 34392 |
| Bytes | 1542384 (1506.2 KiB) |
| Top-level items | 362 |
| Items (nested included) | 1083 |
| Functions & methods | 832 |
| Free functions | 114 — 113 top-level, 1 declared inside a body |
| Impl blocks | 12 |
| Trait impls | 7 |
| Types | 72 |
| Traits | 0 |
| Tests | 0 in 3 test module(s) |
| Doc coverage | 339 / 1068 (31.7%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 5 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 2 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 27978 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 3345–31322 | 27978 | 81.4% | 669 items |
| `impl Render for EditorSurface` | trait impl | 32037–32802 | 766 | 2.2% | 1 items |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 31355–31870 | 516 | 1.5% | 8 items |
| `WorkspaceWindow` | struct | 2940–3332 | 393 | 1.1% | 187 members |
| `impl Render for WorkspaceWindow` | trait impl | 32804–33043 | 240 | 0.7% | 1 items |
| `impl EditorTextLayout` | impl | 1901–2138 | 238 | 0.7% | 9 items |
| `impl EditorSurface` | impl | 2620–2712 | 93 | 0.3% | 4 items |
| `impl EditorPreparedBlockCache` | impl | 2387–2457 | 71 | 0.2% | 4 items |
| `impl EditorShapedLineCache` | impl | 2459–2526 | 68 | 0.2% | 4 items |
| `impl EditorNumberShapeCache` | impl | 2528–2595 | 68 | 0.2% | 4 items |
| `impl SettingsSection` | impl | 1618–1657 | 40 | 0.1% | 3 items |
| `EditorScrollRequest` | struct | 2845–2879 | 35 | 0.1% | 5 members |

<a id="f8-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 114 | 2249 | 6.5% |
| method | 718 | 29499 | 85.8% |
| struct | 55 | 863 | 2.5% |
| enum | 17 | 158 | 0.5% |
| type alias | 2 | 14 | 0.0% |
| impl | 12 | 28634 | 83.3% |
| trait impl | 7 | 1595 | 4.6% |
| const | 132 | 442 | 1.3% |
| mod | 11 | 14 | 0.0% |
| use | 15 | 159 | 0.5% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 832 — `&self` 200, `&mut self` 508, `self` 3, no receiver 121, `async` 0
- **Visibility**: 4 `pub`, 2 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 1077 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 339 / 1068 (31.7%) of documentable items

<a id="f8-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–3            3  use           —            crate::platform::media_session::{MediaSession, MediaSessionEven… 
     4–82          79  use           —            crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit},… 
    83–83           1  use           —            async_channel::{Receiver, Sender}                                
    84–93          10  use           —            gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyl… 
    94–136         43  use           —            inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf… 
   137–141          5  use           —            inkvault_search_index::{IndexCommand, IndexDocument, IndexExpec… 
   142–151         10  use           —            std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, Ve… 
   153–153          1  const         —            EVENT_PUMP                                                       
   154–154          1  const         —            AUTOSAVE_DELAY                                                   
   155–155          1  const         —            SEARCH_DELAY                                                     
   156–156          1  const         —            SPOTLIGHT_CONTENT_DELAY                                          
   157–157          1  const         —            CARET_BLINK                                                      
   162–162          1  const         —            CARET_REVEAL_PRECISE_FRAMES                                      
   163–163          1  const         —            CARET_ENTER_SCROLL_FRAMES                                        
   164–164          1  const         —            CARET_ENTER_SCROLL_FRAME                                         
   165–165          1  const         —            SESSION_WRITE_DELAY                                              
   166–166          1  const         —            LIVE_VIEW_STATE_CAPTURE_INTERVAL                                 
   167–167          1  const         —            SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL                              
   168–168          1  const         —            INDEX_HEALTH_RECHECK_DELAY                                       
   174–174          1  const         —            EXTERNAL_EXISTENCE_POLL_INTERVAL                                 
   179–179          1  const         —            EXTERNAL_EXISTENCE_ACTIVATION_FLOOR                              
   180–180          1  const         —            SCROLLBAR_INSET                                                  
   181–181          1  const         —            SCROLLBAR_WIDTH                                                  
   182–182          1  const         —            SCROLLBAR_MIN_THUMB                                              
   189–189          1  const         —            SIDEBAR_RESIZE_GRAB_WIDTH                                        
   190–190          1  const         —            SIDEBAR_RESIZE_GRAB_OUTSIDE                                      
   191–191          1  const         —            SIDEBAR_RESIZE_GRAB_GROUP                                        
   193–204         12  const         —            SIDEBAR_FILTER_HEIGHT                                            
   205–205          1  const         —            SIDEBAR_FILTER_INPUT_HEIGHT                                      
   206–212          7  const         —            SIDEBAR_FILTER_CLEAR_SIZE                                        
   213–213          1  const         —            SIDEBAR_FILTER_CLEAR_INSET                                       
   214–215          2  const         —            SIDEBAR_FILTER_CLEAR_RESERVE                                     
   217–224          8  const         —            FLAT_ROW_PREVIEW_MAX_CHARS                                       
   226–231          6  const         —            FLAT_PREVIEW_WINDOW_BACK                                         
   233–238          6  const         —            FLAT_PREVIEW_WINDOW_AHEAD                                        
   240–245          6  const         —            FLAT_PREVIEW_CACHE_MAX                                           
   247–248          2  const         —            FLAT_TWO_LINE_LINE_HEIGHT                                        
   250–252          3  const         —            FLAT_TWO_LINE_PREVIEW_SCALE                                      
   254–254          1  const         —            INLINE_TITLE_FONT_SCALE                                          
   255–255          1  const         —            INLINE_TITLE_ROW_HEIGHT                                          
   256–258          3  const         —            INLINE_TITLE_BOTTOM_PADDING                                      
   259–259          1  const         —            TREE_DRAG_THRESHOLD_PX                                           
   260–260          1  const         —            ACTIVITY_RAIL_DRAG_THRESHOLD_PX                                  
   261–267          7  const         —            ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER                               
   268–268          1  const         —            EDITOR_TOOLBAR_HORIZONTAL_PADDING                                
   269–276          8  const         —            TOPBAR_CONTROL_WIDTH                                             
   277–277          1  const         —            TOPBAR_CONTROL_HEIGHT                                            
   278–278          1  const         —            TOPBAR_ICON_SIZE                                                 
   279–279          1  const         —            EDITOR_TOOLBAR_CONTROL_GAP                                       
   280–287          8  const         —            NORMAL_TOPBAR_HEIGHT                                             
   288–295          8  const         —            WINDOWS_CAPTION_BUTTON_WIDTH                                     
   296–302          7  const         —            WINDOWS_FLOATING_CAPTION_HEIGHT                                  
   304–304          1  mod           —            caption                                                          
   305–305          1  use           —            caption::*                                                       
   307–307          1  const         —            TABBAR_HEIGHT                                                    
   309–314          6  const         —            STATUS_BAR_HEIGHT                                                
   316–321          6  const         —            RAIL_BUTTON_SIZE                                                 
   322–322          1  const         —            RAIL_ICON_SIZE                                                   
   323–323          1  const         —            RAIL_ITEM_GAP                                                    
   324–324          1  const         —            RAIL_HORIZONTAL_PADDING                                          
   326–331          6  const         —            RAIL_SECTION_DIVIDER_WIDTH                                       
   332–332          1  const         —            RAIL_SECTION_DIVIDER_HEIGHT                                      
   333–333          1  const         —            RAIL_SECTION_DIVIDER_ALPHA                                       
   335–348         14  const         —            MAX_ACTIVITY_RAIL_PLUGIN_MODES                                   
   349–349          1  const         —            ACTIVITY_RAIL_INLINE_PLUGIN_MODES                                
   351–356          6  const         —            ACTIVITY_RAIL_OVERFLOW_COLUMNS                                   
   358–363          6  type alias    —            ActivityRailPluginEntry                                          
   365–382         18  fn            —            split_activity_rail_plugins                                      
   384–398         15  fn            —            rail_section_divider                                             
   400–405          6  const         —            TOP_CHROME_COLLAPSED_WIDTH                                       
   407–413          7  const         —            SEARCH_MIN_INDEXED_QUERY_CHARS                                   
   414–414          1  const         —            GIT_HISTORY_POPUP_GAP                                            
   415–415          1  const         —            EDITOR_SCROLL_FALLBACK_ROW_HEIGHT                                
   420–420          1  const         —            EDITOR_DRAG_AUTOSCROLL_BAND                                      
   421–421          1  const         —            EDITOR_DRAG_AUTOSCROLL_MAX_STEP                                  
   422–422          1  const         —            EDITOR_DRAG_AUTOSCROLL_TICK                                      
   426–426          1  const         —            EDITOR_LIST_OVERDRAW_PX                                          
   430–430          1  const         —            EDITOR_PREPARED_BLOCK_CACHE_LIMIT                                
   431–431          1  const         —            EDITOR_SHAPED_LINE_CACHE_LIMIT                                   
   432–432          1  const         —            EDITOR_NUMBER_SHAPE_CACHE_LIMIT                                  
   433–435          3  const         —            EDITOR_TABLE_METRICS_CACHE_LIMIT                                 
   436–437          2  const         —            TABLE_CELL_PADDING_X                                             
   438–439          2  const         —            TABLE_CELL_RULE_WIDTH                                            
   440–441          2  const         —            TABLE_ROW_EDGE_WIDTH                                             
   442–442          1  const         —            TRANSFORM_PREVIEW_OVERDRAW_PX                                    
   443–443          1  const         —            GIT_STATUS_DELAY                                                 
   444–444          1  const         —            GIT_CHANGES_REFRESH_INTERVAL                                     
   445–445          1  const         —            GIT_HISTORY_LIMIT                                                
   446–446          1  const         —            MINIMAP_UPDATE_DELAY                                             
   447–447          1  const         —            MINIMAP_RETRY_DELAY                                              
   448–448          1  const         —            MINIMAP_AUTO_LINE_THRESHOLD                                      
   449–449          1  const         —            MINIMAP_WHEEL_LINE_PX                                            
   450–450          1  const         —            MINIMAP_WHEEL_SCROLL_MULTIPLIER                                  
   451–451          1  const         —            MINIMAP_DRAG_THRESHOLD_PX                                        
   452–452          1  const         —            SCROLL_TO_TOP_FRAMES                                             
   453–453          1  const         —            SCROLL_TO_TOP_FRAME                                              
   454–463         10  const         —            EDITOR_SCROLL_TWEEN_FRAMES                                       
   464–464          1  const         —            EDITOR_SCROLL_TWEEN_FRAME                                        
   465–479         15  const         —            PAGE_SCROLL_OVERLAP_LINES                                        
   480–482          3  const         —            PAGE_SCROLL_HISTORY_LIMIT                                        
   483–483          1  const         —            BASE_REM_SIZE                                                    
   484–484          1  const         —            UI_ZOOM_STEP                                                     
   485–486          2  const         —            EDITOR_FONT_SIZE_STEP                                            
   487–489          3  const         —            EDITOR_FONT_SIZE_MIN                                             
   490–490          1  const         —            EDITOR_FONT_SIZE_MAX                                             
   491–493          3  const         —            FIND_FIELD_FONT_BASE                                             
   495–501          7  const         —            FIND_BAR_STANDARD_WIDTH                                          
   502–506          5  const         —            FIND_BAR_MIN_WIDTH                                               
   507–508          2  const         —            FIND_BAR_EDGE_INSET                                              
   509–516          8  const         —            FIND_BAR_WIDEN_STRIP_WIDTH                                       
   517–521          5  const         —            FIND_BAR_CONTROL_SIZE                                            
   522–523          2  const         —            FIND_BAR_OPTION_SIZE                                             
   524–530          7  const         —            FIND_BAR_OPTIONS_WIDTH                                           
   531–532          2  const         —            FIND_BAR_GAP                                                     
   533–535          3  const         —            FIND_BAR_OPTION_GAP                                              
   536–540          5  const         —            FIND_BAR_ACTION_WIDTH                                            
   541–542          2  const         —            FIND_BAR_FIELD_COLUMN                                            
   543–565         23  const         —            FIND_BAR_COLUMNS                                                 
   567–572          6  const         —            FIND_BAR_ALL_WIDTH                                               
   574–579          6  const         —            _                                                                
   581–582          2  const         —            FIND_EVENT_TTL                                                   
   584–589          6  const         —            FIND_EVENT_FADE                                                  
   591–596          6  const         —            FIND_COUNT_ALPHA                                                 
   597–597          1  const         —            FIND_COUNT_EMPTY_ALPHA                                           
   598–598          1  const         —            FIND_EVENT_ALPHA                                                 
   600–607          8  const         —            FIND_REGEX_METACHARACTERS                                        
   609–614          6  const         —            FIND_END_OF_MATCHES_NOTICE                                       
   615–615          1  const         —            FIND_START_OF_MATCHES_NOTICE                                     
   616–622          7  const         —            FIND_COUNT_PENDING_LABEL                                         
   623–625          3  const         —            FIND_NO_MORE_BELOW                                               
   626–626          1  const         —            FIND_NO_MORE_ABOVE                                               
   628–632          5  const         —            FIND_MATCH_OUTLINE_WIDTH                                         
   633–638          6  const         —            FIND_MATCH_CORNER_RADIUS                                         
   640–645          6  const         —            TOOLTIP_PREVIEW_LINE_CHARS                                       
   647–653          7  fn            —            find_field_slot                                                  
   655–655          1  mod           —            editor_page_math                                                 
   656–656          1  use           —            editor_page_math::*                                              
   658–664          7  const         —            SPINNER_GLYPH_STEP                                               
   666–681         16  fn            —            loading_spinner_glyph                                            
   683–689          7  fn            —            search_result_tooltip_key                                        
   691–711         21  fn            —            spotlight_title_text                                             
   713–721          9  fn            —            spotlight_highlight_terms                                        
   723–725          3  fn            —            activity_rail_plugin_key                                         
   727–740         14  fn            —            ordered_visible_activity_rail_keys                               
   742–789         48  fn            —            reordered_activity_rail_preference                               
   791–793          3  fn            —            minimap_wheel_scroll_distance                                    
   795–803          9  const         —            TREE_LABEL_OPTIONS                                               
   805–815         11  fn            —            tree_label_color                                                 
   817–824          8  const         —            TAB_LABEL_TINT_ALPHA                                             
   825–825          1  const         —            TAB_LABEL_TINT_ALPHA_ACTIVE                                      
   827–853         27  fn            —            tab_ground                                                       
   855–866         12  fn            —            tab_label_color_name                                             
   868–902         35  fn            —            selection_highlight_halves                                       
   904–910          7  fn            —            unix_now_ms                                                      
   912–912          1  mod           —            fmt                                                              
   913–913          1  use           —            fmt::*                                                           
   915–924         10  fn            —            next_git_auto_commit_interval                                    
   926–935         10  fn            —            effective_external_status                                        
   937–950         14  fn            —            external_entry_needs_save_as                                     
   952–974         23  fn            —            external_status_color                                            
   976–982          7  fn            —            external_status_has_dot                                          
   984–1051        68  fn            —            external_status_control                                          
  1053–1076        24  fn            —            flat_node_display_name                                           
  1078–1090        13  struct        —            FlatPreviewEntry                                                 
  1092–1116        25  fn            —            flat_row_preview                                                 
  1118–1133        16  fn            —            flat_preview_window                                              
  1135–1175        41  fn            —            rebase_source_ranges_after_edit                                  
  1184–1189         6  fn            —            normalize_editor_paste_text                                      
  1191–1214        24  fn            —            shaped_single_line_width                                         
  1216–1248        33  fn            —            filter_match_highlights                                          
  1250–1295        46  fn            —            trailing_ellipsis_to_width                                       
  1297–1418       122  fn            —            excerpt_around_ranges_to_width                                   
  1420–1457        38  fn            —            match_centred_char_window                                        
  1459–1459         1  mod           —            landing                                                          
  1460–1460         1  use           pub          landing::LandingWindow                                           
  1462–1467         6  enum          —            RenameSurface                                                    
  1469–1480        12  struct        —            RenameEdit                                                       
  1482–1487         6  struct        —            ExpectedSelfRename                                               
  1489–1508        20  struct        —            PendingRenamePreview                                             
  1510–1521        12  struct        —            PendingGitRenameDecision                                         
  1523–1529         7  struct        —            GitRenameInFlight                                                
  1531–1540        10  enum          —            ContextMenuTarget                                                
  1542–1548         7  struct        —            ContextMenuState                                                 
  1550–1565        16  struct        —            ContextMenuSpelling                                              
  1567–1571         5  const         —            CONTEXT_MENU_SPELLING_ROWS                                       
  1573–1581         9  const         —            CONTEXT_MENU_SPELLING_ROW_IDS                                    
  1583–1587         5  struct        —            PendingSpellSuggestion                                           
  1589–1598        10  struct        —            SpellSuggestionMenu                                              
  1600–1604         5  enum          —            NavigationDisposition                                            
  1606–1616        11  enum          —            SettingsSection                                                  
  1618–1657        40  impl          —            impl SettingsSection                                             → [impl](#f8-at-1618)
  1659–1665         7  enum          —            FontSettingTarget                                                
  1667–1676        10  impl          —            impl FontSettingTarget                                           → [impl](#f8-at-1667)
  1678–1678         1  mod           —            settings                                                         
  1679–1679         1  use           pub          settings::SettingsWindow                                         
  1681–1695        15  fn            —            plugin_manifest_color                                            
  1697–1705         9  enum          —            ScrollbarKind                                                    
  1707–1711         5  struct        —            ScrollbarDrag                                                    
  1713–1720         8  struct        —            MinimapPointerGesture                                            
  1722–1726         5  enum          —            SidebarFileView                                                  
  1728–1733         6  enum          —            SidebarPanelMode                                                 
  1735–1741         7  struct        —            TreeDragState                                                    
  1743–1747         5  enum          —            ActivityRailSection                                              
  1749–1753         5  struct        —            ActivityRailItem                                                 
  1755–1760         6  struct        —            ActivityRailDragState                                            
  1762–1769         8  type alias    —            SidebarFilterState                                               
  1771–1789        19  enum          —            FileOperationKind                                                
  1791–1809        19  impl          —            impl FileOperationKind                                           → [impl](#f8-at-1791)
  1811–1815         5  struct        —            PendingFileOperation                                             
  1817–1821         5  struct        —            PendingVaultSwitch                                               
  1823–1827         5  struct        —            ExternalClosePrompt                                              
  1829–1834         6  struct        —            EditorShapedLineLayout                                           
  1836–1846        11  fn            —            wrapped_row_index                                                
  1848–1893        46  fn            —            match_row_segments                                               
  1895–1899         5  enum          —            EditorTextLayout                                                 
  1901–2138       238  impl          —            impl EditorTextLayout                                            → [impl](#f8-at-1901)
  2140–2151        12  struct        —            EditorBlockLayout                                                
  2153–2157         5  impl          —            impl EditorBlockLayout                                           → [impl](#f8-at-2153)
  2159–2169        11  fn            —            editor_block_layout_for_line                                     
  2171–2186        16  struct        —            EditorPointerRowLayout                                           
  2188–2195         8  struct        —            EditorPointerCellLayout                                          
  2197–2208        12  struct        —            EditorDragAutoscroll                                             
  2210–2222        13  struct        —            PendingEditorBlockLayout                                         
  2224–2234        11  impl          —            impl PendingEditorBlockLayout                                    → [impl](#f8-at-2224)
  2236–2242         7  struct        —            PendingTransformPreview                                          
  2244–2248         5  struct        —            PluginCommandChoice                                              
  2250–2260        11  struct        —            PluginCommandPicker                                              
  2262–2268         7  struct        —            EditorFontMetricsCache                                           
  2270–2277         8  struct        —            EditorPreparedBlockKey                                           
  2279–2282         4  struct        —            EditorPreparedBlockCacheEntry                                    
  2284–2289         6  struct        —            EditorPreparedBlockCache                                         
  2291–2295         5  struct        —            EditorShapedLineKey                                              
  2297–2300         4  struct        —            EditorShapedLineCacheEntry                                       
  2302–2307         6  struct        —            EditorShapedLineCache                                            
  2309–2314         6  struct        —            EditorNumberShapeKey                                             
  2316–2319         4  struct        —            EditorNumberShapeCacheEntry                                      
  2321–2326         6  struct        —            EditorNumberShapeCache                                           
  2328–2333         6  struct        —            EditorTableMetrics                                               
  2335–2339         5  struct        —            EditorTableMetricsEntry                                          
  2341–2351        11  struct        —            EditorTableMetricsCache                                          
  2353–2385        33  impl          —            impl EditorTableMetricsCache                                     → [impl](#f8-at-2353)
  2387–2457        71  impl          —            impl EditorPreparedBlockCache                                    → [impl](#f8-at-2387)
  2459–2526        68  impl          —            impl EditorShapedLineCache                                       → [impl](#f8-at-2459)
  2528–2595        68  impl          —            impl EditorNumberShapeCache                                      → [impl](#f8-at-2528)
  2597–2604         8  struct        —            EditorTypographySignature                                        
  2606–2618        13  struct        —            EditorSurface                                                    
  2620–2712        93  impl          —            impl EditorSurface                                               → [impl](#f8-at-2620)
  2714–2721         8  struct        —            TreeProjectionCache                                              
  2723–2738        16  fn            —            tree_projection_cache_matches                                    
  2740–2742         3  struct        —            ControlTooltip                                                   
  2744–2758        15  trait impl    —            impl Render for ControlTooltip                                   → [impl](#f8-at-2744)
  2760–2764         5  enum          —            FileTooltipPlacement                                             
  2766–2774         9  struct        —            FileTooltipOverlay                                               
  2776–2785        10  struct        —            FileTooltipPreview                                               
  2787–2789         3  struct        —            TtsRenderQueueTooltip                                            
  2791–2813        23  trait impl    —            impl Render for TtsRenderQueueTooltip                            → [impl](#f8-at-2791)
  2815–2820         6  struct        —            QueuedTtsRender                                                  
  2822–2826         5  struct        —            PendingTtsConsent                                                
  2828–2835         8  enum          —            PendingTtsAction                                                 
  2837–2843         7  struct        —            PendingReadAloudDocumentChange                                   
  2845–2879        35  struct        —            EditorScrollRequest                                              
  2881–2898        18  enum          —            EditorPageTurn                                                   
  2900–2911        12  struct        —            CodeCopyConfirmation                                             
  2913–2914         2  const         —            CODE_COPY_CONFIRMATION_TTL                                       
  2916–2921         6  const         —            CODE_COPY_CONTROL_MIN_WIDTH                                      
  2923–2938        16  struct        —            ReplaceUndoReveal                                                
  2940–3332       393  struct        pub          WorkspaceWindow                                                  
  3334–3343        10  enum          —            LinkDestination                                                  
  3345–31322    27978  impl          —            impl WorkspaceWindow                                             → [impl](#f8-at-3345)
 31324–31353       30  trait impl    —            impl Drop for WorkspaceWindow                                    → [impl](#f8-at-31324)
 31355–31870      516  trait impl    —            impl EntityInputHandler for WorkspaceWindow                      → [impl](#f8-at-31355)
 31872–31876        5  trait impl    —            impl Focusable for WorkspaceWindow                               → [impl](#f8-at-31872)
 31878–31906       29  fn            —            editor_block_has_dynamic_decorations                             
 31908–31922       15  fn            —            editor_block_is_shaped_line_eligible                             
 31924–31984       61  fn            —            editor_shaped_text_runs                                          
 31986–32003       18  fn            —            shape_editor_static_line                                         
 32005–32029       25  fn            —            shape_editor_number                                              
 32031–32031        1  mod           —            table_layout                                                     
 32032–32032        1  use           —            table_layout::*                                                  
 32034–32034        1  mod           —            editor_render                                                    
 32035–32035        1  use           —            editor_render::*                                                 
 32037–32802      766  trait impl    —            impl Render for EditorSurface                                    → [impl](#f8-at-32037)
 32804–33043      240  trait impl    —            impl Render for WorkspaceWindow                                  → [impl](#f8-at-32804)
 33045–33056       12  fn            —            compact_single_line_preview                                      
 33058–33058        1  mod           —            find_helpers                                                     
 33059–33059        1  use           —            find_helpers::*                                                  
 33061–33084       24  fn            —            replacement_summary                                              
 33086–33093        8  fn            —            character_count                                                  
 33095–33106       12  fn            —            editor_pointer_row_for_point                                     
 33108–33125       18  fn            —            spelling_block_height                                            
 33127–33142       16  fn            —            editor_offset_for_pointer                                        
 33144–33165       22  fn            —            source_offset_for_pointer_row                                    
 33167–33190       24  fn            —            pointer_cell_for_point                                           
 33192–33205       14  fn            —            pointer_cell_horizontal_distance                                 
 33207–33228       22  fn            —            editor_pointer_row_for_selection                                 
 33230–33241       12  fn            —            pointer_row_vertical_distance                                    
 33243–33273       31  fn            —            source_offset_for_pointer                                        
 33275–33284       10  fn            —            clamp_char_boundary                                              
 33286–33299       14  fn            —            rename_cursor_for_position                                       
 33301–33306        6  enum          —            RenameWordClass                                                  
 33308–33316        9  fn            —            rename_word_class                                                
 33318–33356       39  fn            —            rename_word_range                                                
 33358–33372       15  fn            pub(crate)   word_range_utf16                                                 
 33374–33392       19  fn            —            apply_rename_pointer_press                                       
 33394–33398        5  fn            —            rename_selection_range                                           
 33400–33406        7  fn            —            rename_prepare_selection                                         
 33408–33416        9  fn            —            rename_finish_selection                                          
 33418–33424        7  fn            —            rename_finish_pointer_selection                                  
 33426–33434        9  fn            —            delete_rename_selection                                          
 33436–33446       11  fn            —            replace_rename_selection                                         
 33448–33467       20  fn            —            sanitize_save_suggestion                                         
 33469–33476        8  fn            —            previous_char_boundary                                           
 33478–33484        7  fn            —            next_char_boundary                                               
 33486–33510       25  fn            —            caret_visibility_scroll_delta                                    
 33512–33533       22  fn            —            editor_platform_replacement_range                                
 33535–33547       13  fn            —            editor_body_layout_local_byte                                    
 33549–33574       26  fn            —            code_block_rounding                                              
 33576–33601       26  fn            —            code_block_copy_range                                            
 33603–33611        9  fn            —            git_history_date_label                                           
 33613–33615        3  fn            —            git_history_day_label                                            
 33617–33624        8  fn            —            editor_selection_anchor_offset                                   
 33626–33635       10  fn            —            editor_current_selection_range                                   
 33637–33660       24  fn            —            editor_source_offset_from_utf16                                  
 33662–33669        8  fn            —            editor_source_range_from_utf16                                   
 33671–33679        9  fn            —            editor_utf16_range_from_source                                   
 33681–33700       20  fn            pub(crate)   utf8_offset_for_utf16_in_str                                     
 33702–33711       10  fn            —            ui_text_scale                                                    
 33713–33715        3  fn            —            scaled_ui_text_px                                                
 33717–33720        4  fn            —            ui_text_px                                                       
 33722–33729        8  fn            —            ui_px                                                            
 33731–33760       30  fn            —            editor_drag_autoscroll_step                                      
 33762–33782       21  fn            —            read_aloud_highlight_for_revision                                
 33784–33796       13  struct        —            EditorScrollbarFrameUnits                                        
 33798–33820       23  enum          —            EditorPositionAuthority                                          
 33822–33865       44  fn            —            editor_scrollbar_frame_units                                     
 33867–33885       19  fn            —            wrap_aware_visible_units                                         
 33887–33893        7  fn            —            scrollbar_progress_from_units                                    
 33895–33925       31  fn            —            measured_block_line_height                                       
 33927–33934        8  fn            —            stable_block_span                                                
 33936–33957       22  fn            —            stable_block_height                                              
 33959–33969       11  fn            —            stable_fraction_within_block                                     
 33971–34000       30  fn            —            stable_offset_within_block                                       
 34002–34009        8  fn            —            center_fixed_row_list_item                                       
 34011–34027       17  fn            —            vertical_scrollbar_geometry                                      
 34029–34091       63  fn            —            start_watcher_service                                            
 34093–34213      121  fn            —            start_initial_index                                              
 34215–34238       24  fn            —            index_document                                                   
 34240–34253       14  fn            —            selected_character_count                                         
 34255–34271       17  fn            —            read_aloud_offset_in_chunk                                       
 34273–34281        9  fn            —            read_aloud_position                                              
 34283–34301       19  fn            —            focus_mode_panel_transition                                      
 34303–34305        3  fn            —            path_is_within                                                   
 34307–34309        3  fn            —            normalize_rename_stem                                            
 34311–34318        8  fn            —            rename_scroll_offset                                             
 34320–34334       15  fn            —            rename_lane_width                                                
 34336–34350       15  fn            —            rename_target_relative_path                                      
 34352–34364       13  fn            —            watcher_echo_matches_known_rename                                
 34366–34377       12  fn            —            rewritten_relative_path                                          
 34379–34383        5  fn            —            is_markdown_path                                                 
 34385–34386        2  mod           —            tests                                                            → [tests](#f8-tests)
 34388–34389        2  mod           —            iteration33_table_layout_tests                                   → [tests](#f8-tests)
 34391–34392        2  mod           —            iteration27_rename_tests                                         → [tests](#f8-tests)
```

<a id="f8-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsSection`](#f8-at-1618) | impl | 1618–1657 | 40 | 0.1% | 3 | 3 |
| [`impl FontSettingTarget`](#f8-at-1667) | impl | 1667–1676 | 10 | 0.0% | 1 | 1 |
| [`impl FileOperationKind`](#f8-at-1791) | impl | 1791–1809 | 19 | 0.1% | 2 | 2 |
| [`impl EditorTextLayout`](#f8-at-1901) | impl | 1901–2138 | 238 | 0.7% | 9 | 9 |
| [`impl EditorBlockLayout`](#f8-at-2153) | impl | 2153–2157 | 5 | 0.0% | 1 | 1 |
| [`impl PendingEditorBlockLayout`](#f8-at-2224) | impl | 2224–2234 | 11 | 0.0% | 1 | 1 |
| [`impl EditorTableMetricsCache`](#f8-at-2353) | impl | 2353–2385 | 33 | 0.1% | 2 | 2 |
| [`impl EditorPreparedBlockCache`](#f8-at-2387) | impl | 2387–2457 | 71 | 0.2% | 4 | 4 |
| [`impl EditorShapedLineCache`](#f8-at-2459) | impl | 2459–2526 | 68 | 0.2% | 4 | 4 |
| [`impl EditorNumberShapeCache`](#f8-at-2528) | impl | 2528–2595 | 68 | 0.2% | 4 | 4 |
| [`impl EditorSurface`](#f8-at-2620) | impl | 2620–2712 | 93 | 0.3% | 4 | 4 |
| [`impl Render for ControlTooltip`](#f8-at-2744) | trait impl | 2744–2758 | 15 | 0.0% | 1 | 1 |
| [`impl Render for TtsRenderQueueTooltip`](#f8-at-2791) | trait impl | 2791–2813 | 23 | 0.1% | 1 | 1 |
| [`impl WorkspaceWindow`](#f8-at-3345) | impl | 3345–31322 | 27978 | 81.4% | 669 | 669 |
| [`impl Drop for WorkspaceWindow`](#f8-at-31324) | trait impl | 31324–31353 | 30 | 0.1% | 1 | 1 |
| [`impl EntityInputHandler for WorkspaceWindow`](#f8-at-31355) | trait impl | 31355–31870 | 516 | 1.5% | 8 | 8 |
| [`impl Focusable for WorkspaceWindow`](#f8-at-31872) | trait impl | 31872–31876 | 5 | 0.0% | 1 | 1 |
| [`impl Render for EditorSurface`](#f8-at-32037) | trait impl | 32037–32802 | 766 | 2.2% | 1 | 1 |
| [`impl Render for WorkspaceWindow`](#f8-at-32804) | trait impl | 32804–33043 | 240 | 0.7% | 1 | 1 |

<a id="f8-at-1618"></a>

#### `impl SettingsSection` — lines 1618–1657 · 40 lines · 3 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1619–1630 | 12 | — | self | 8 | 1 | `title` | — |
| 1632–1643 | 12 | — | self | 8 | 1 | `preference` | — |
| 1645–1656 | 12 | — | — | 8 | 1 | `from_preference` | — |

<a id="f8-at-1667"></a>

#### `impl FontSettingTarget` — lines 1667–1676 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1668–1675 | 8 | — | self | 4 | 1 | `title` | — |

<a id="f8-at-1791"></a>

#### `impl FileOperationKind` — lines 1791–1809 · 19 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1792–1799 | 8 | — | &self | 1 | 1 | `source` | — |
| 1801–1808 | 8 | — | &self | 4 | 1 | `progress_message` | — |

<a id="f8-at-1901"></a>

#### `impl EditorTextLayout` — lines 1901–2138 · 238 lines · 9 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1902–1907 | 6 | — | &self | 2 | 1 | `len` | — |
| 1909–1914 | 6 | — | &self | 2 | 1 | `line_height` | — |
| 1916–1923 | 8 | — | &self | 2 | 3 | `bounds` | — |
| 1925–1937 | 13 | — | &self | 2 | 2 | `position_for_index` | — |
| 1939–1960 | 22 | — | &self | 0 | 5 | `starts_a_wrapped_row` | Whether `index` sits exactly on a soft-wrap boundary — that is, whether it is the first byte |
| 1962–1977 | 16 | — | &self | 1 | 1 | `caret_position_for_index` | Caret affinity differs from selection geometry at an exact soft-wrap boundary: GPUI's |
| 1979–2031 | 53 | — | &self | 1 | 3 | `spoken_row_extent` | The **visual row** that `index` starts on, as `(top, width)` in window coordinates: where |
| 2033–2115 | 83 | — | &self | 3 | 4 | `range_row_rects` | The rectangles a byte range covers, one per visual row it spans, in window coordinates. |
| 2117–2137 | 21 | — | &self | 4 | 3 | `index_for_position` | — |

<a id="f8-at-2153"></a>

#### `impl EditorBlockLayout` — lines 2153–2157 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2154–2156 | 3 | — | &self | 0 | 0 | `block` | — |

<a id="f8-at-2224"></a>

#### `impl PendingEditorBlockLayout` — lines 2224–2234 · 11 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2225–2233 | 9 | — | — | 0 | 0 | `text` | A row that is one run of text: one layout, no cells. Every row except a rendered Markdown |

<a id="f8-at-2353"></a>

#### `impl EditorTableMetricsCache` — lines 2353–2385 · 33 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2354–2366 | 13 | — | &self | 0 | 2 | `get` | — |
| 2368–2384 | 17 | — | &mut self | 1 | 1 | `insert` | — |

<a id="f8-at-2387"></a>

#### `impl EditorPreparedBlockCache` — lines 2387–2457 · 71 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2388–2391 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 2393–2431 | 39 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 2433–2439 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 2441–2456 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f8-at-2459"></a>

#### `impl EditorShapedLineCache` — lines 2459–2526 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2460–2463 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 2465–2500 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 2502–2508 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 2510–2525 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f8-at-2528"></a>

#### `impl EditorNumberShapeCache` — lines 2528–2595 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2529–2532 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 2534–2569 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 2571–2577 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 2579–2594 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f8-at-2620"></a>

#### `impl EditorSurface` — lines 2620–2712 · 93 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2621–2638 | 18 | — | — | 0 | 1 | `new` | — |
| 2640–2650 | 11 | — | &mut self | 1 | 2 | `projection_generation` | — |
| 2652–2672 | 21 | — | &mut self | 1 | 1 | `typography_generation` | — |
| 2674–2711 | 38 | — | &mut self | 2 | 2 | `editor_text_metrics` | — |

<a id="f8-at-2744"></a>

#### `impl Render for ControlTooltip` — lines 2744–2758 · 15 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2745–2757 | 13 | — | &mut self | 0 | 0 | `render` | — |

<a id="f8-at-2791"></a>

#### `impl Render for TtsRenderQueueTooltip` — lines 2791–2813 · 23 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2792–2812 | 21 | — | &mut self | 1 | 1 | `render` | — |

<a id="f8-at-3345"></a>

#### `impl WorkspaceWindow` — lines 3345–31322 · 27978 lines · 669 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 3346–3741 | 396 | pub | — | 16 | 7 | `new` | 1 await |
| 3743–4062 | 320 | — | &mut self | 44 | 4 | `tick` | — |
| 4064–4067 | 4 | — | &mut self | 0 | 0 | `reset_caret_blink` | — |
| 4069–4074 | 6 | — | &mut self | 0 | 0 | `show_notice` | — |
| 4076–4109 | 34 | — | &mut self | 1 | 6 | `confirm_code_copy` | 1 await · Put `COPIED` on the code block that was just copied, and take it off again on its own. |
| 4111–4125 | 15 | — | &mut self | 0 | 0 | `show_find_event` | Put a message on the find bar's own event line for [`FIND_EVENT_TTL`]. |
| 4127–4148 | 22 | — | &self | 0 | 1 | `plugin_tts_backend` | — |
| 4150–4163 | 14 | — | &self | 1 | 2 | `read_aloud_backend_from_settings` | — |
| 4165–4185 | 21 | — | &mut self | 1 | 1 | `select_read_aloud_provider` | — |
| 4187–4212 | 26 | — | &mut self | 2 | 2 | `cycle_read_aloud_provider` | — |
| 4214–4229 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_voice` | — |
| 4231–4246 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_model` | — |
| 4248–4253 | 6 | — | &mut self | 0 | 0 | `adjust_read_aloud_speed` | — |
| 4255–4268 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_style` | — |
| 4270–4283 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_request_mode` | — |
| 4285–4296 | 12 | — | &mut self | 0 | 0 | `adjust_read_aloud_chunk_target` | — |
| 4298–4308 | 11 | — | &mut self | 1 | 1 | `start_read_aloud_from_ui` | Start or resume without turning an already playing session into Pause. The central launch |
| 4310–4333 | 24 | — | &mut self | 1 | 1 | `set_read_aloud_follow` | — |
| 4335–4354 | 20 | — | &mut self | 1 | 1 | `disable_read_aloud_follow_for_manual_scroll` | — |
| 4356–4398 | 43 | — | &mut self | 3 | 1 | `disable_read_aloud_follow_for_manual_caret` | A caret the user moved by hand ends follow, exactly like a manual scroll does. |
| 4400–4412 | 13 | — | &self | 0 | 0 | `read_aloud_elapsed_in_chunk` | Audible time already spent inside the chunk being spoken. |
| 4414–4419 | 6 | — | &self | 0 | 1 | `read_aloud_running_anchor` | The still-growing part of the in-chunk position, or `None` while the session is paused. |
| 4421–4429 | 9 | — | &mut self | 0 | 0 | `pause_read_aloud_clock` | Freeze the in-chunk clock at the moment the user pauses. |
| 4431–4442 | 12 | — | &mut self | 0 | 0 | `reset_read_aloud_clock` | Drop the in-chunk position. Chunk transitions, completion, stop, seeks **and a resume** all |
| 4444–4489 | 46 | — | &self | 3 | 1 | `estimate_read_aloud_offset` | The source offset Read Aloud is most likely speaking right now. |
| 4491–4503 | 13 | — | &mut self | 1 | 1 | `update_read_aloud_offset` | Refresh the cached estimate and report whether the highlighted *offset* changed. |
| 4505–4532 | 28 | — | &mut self | 2 | 6 | `drain_open_requests` | Route file-open requests delivered by the operating system. |
| 4534–4582 | 49 | — | &mut self | 5 | 4 | `spawn_import_external_paths` | Import external paths into the live managed workspace without taking a second vault lock. |
| 4584–4589 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_panel` | — |
| 4591–4595 | 5 | — | &mut self | 0 | 0 | `toggle_read_aloud_panel` | — |
| 4597–4606 | 10 | — | &mut self | 0 | 0 | `close_read_aloud_panel` | — |
| 4608–4614 | 7 | — | &mut self | 0 | 0 | `minimize_read_aloud_panel` | — |
| 4616–4626 | 11 | — | &mut self | 1 | 1 | `jump_to_current_read_aloud_chunk` | — |
| 4628–4633 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_settings` | — |
| 4635–4638 | 4 | — | &mut self | 0 | 0 | `close_read_aloud_settings` | — |
| 4640–4661 | 22 | — | &mut self | 2 | 1 | `configure_read_aloud_plugin` | — |
| 4663–4680 | 18 | — | &self | 8 | 3 | `read_aloud_status_label` | — |
| 4682–4750 | 69 | — | &self | 18 | 4 | `read_aloud_buffer_debug_line` | — |
| 4752–4761 | 10 | — | &self | 1 | 1 | `read_aloud_buffer_state_color` | — |
| 4763–4772 | 10 | — | &self | 6 | 1 | `read_aloud_segment_state_color` | — |
| 4774–4802 | 29 | — | &self | 16 | 2 | `read_aloud_timeline_bucket_color` | — |
| 4804–4854 | 51 | — | &self | 8 | 4 | `read_aloud_recording_debug_line` | — |
| 4856–4873 | 18 | — | &mut self | 1 | 2 | `start_read_aloud_plan` | — |
| 4875–4901 | 27 | — | &mut self | 5 | 3 | `approve_pending_tts_consent` | — |
| 4903–4906 | 4 | — | &mut self | 0 | 0 | `cancel_pending_tts_consent` | — |
| 4908–4954 | 47 | — | &mut self | 2 | 1 | `ensure_current_read_aloud_visible` | — |
| 4956–4972 | 17 | — | &self | 0 | 1 | `read_aloud_targets_active_document` | Whether Read Aloud is engaged on the note on screen. |
| 4974–4987 | 14 | — | &self | 0 | 0 | `read_aloud_is_audible` | Whether the voice is coming out of the speakers right now. |
| 4989–5006 | 18 | — | &self | 0 | 0 | `read_aloud_session_active` | Whether a Read Aloud session is live at all, on any note. |
| 5008–5014 | 7 | — | &self | 0 | 1 | `file_id_for_document` | The file a document belongs to, for navigation back to the spoken note. |
| 5016–5045 | 30 | — | &mut self | 1 | 2 | `follow_read_aloud_position` | Go to the position the voice is reading, opening the spoken note if it is not on screen. |
| 5047–5078 | 32 | — | &mut self | 1 | 1 | `reveal_spoken_document` | Put the reader in front of the note Read Aloud is speaking. |
| 5080–5108 | 29 | — | &mut self | 3 | 2 | `reveal_read_aloud_file` | Put the reader in front of a note Read Aloud is speaking, without destroying a tab. |
| 5110–5122 | 13 | — | &mut self | 0 | 1 | `queue_read_aloud_window` | — |
| 5124–5148 | 25 | — | &mut self | 2 | 3 | `prefetch_read_aloud_following` | — |
| 5150–5205 | 56 | — | &mut self | 7 | 3 | `dispatch_read_aloud_segment` | — |
| 5207–5216 | 10 | — | &self | 0 | 1 | `vault_display_name` | The vault's folder name, for the media session's album line. |
| 5218–5256 | 39 | — | &mut self | 9 | 4 | `drain_media_session_events` | Apply the transport commands the OS media session delivered since the last frame. |
| 5258–5315 | 58 | — | &self | 4 | 3 | `sync_media_session` | Mirror the read-aloud state into the OS media session. |
| 5317–5394 | 78 | — | &mut self | 12 | 4 | `toggle_read_aloud` | — |
| 5396–5440 | 45 | — | &self | 3 | 2 | `build_read_aloud_recording_request` | — |
| 5442–5447 | 6 | — | &mut self | 0 | 0 | `start_read_aloud_render_job` | — |
| 5449–5458 | 10 | — | &mut self | 3 | 3 | `start_next_read_aloud_render` | — |
| 5460–5472 | 13 | — | &mut self | 1 | 1 | `enqueue_read_aloud_recording` | — |
| 5474–5477 | 4 | — | &self | 0 | 0 | `read_aloud_render_count` | — |
| 5479–5508 | 30 | — | &self | 4 | 1 | `read_aloud_render_queue_lines` | — |
| 5510–5567 | 58 | — | &mut self | 7 | 2 | `toggle_read_aloud_recording` | — |
| 5569–5587 | 19 | — | &mut self | 0 | 1 | `cancel_read_aloud_render` | Stop the active render-to-file job. |
| 5589–5598 | 10 | — | &mut self | 1 | 2 | `clear_read_aloud_render_queue` | — |
| 5600–5620 | 21 | — | &mut self | 2 | 1 | `seek_read_aloud_to` | — |
| 5622–5656 | 35 | — | &mut self | 4 | 5 | `move_read_aloud` | — |
| 5658–5665 | 8 | — | &mut self | 0 | 0 | `stop_read_aloud` | — |
| 5667–5703 | 37 | — | &mut self | 2 | 2 | `refresh_read_aloud_after_document_change` | — |
| 5705–5725 | 21 | — | &self | 0 | 1 | `read_aloud_highlights` | Whether the editor should paint the Read Aloud highlight for `document_id` at `revision`. |
| 5727–5744 | 18 | — | &mut self | 1 | 1 | `keep_read_aloud_plan_after_document_change` | — |
| 5746–5749 | 4 | — | &mut self | 0 | 0 | `stop_read_aloud_after_document_change` | — |
| 5751–5758 | 8 | — | &mut self | 0 | 0 | `on_toggle_read_aloud` | — |
| 5759–5766 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_previous` | — |
| 5767–5769 | 3 | — | &mut self | 0 | 0 | `on_read_aloud_next` | — |
| 5770–5777 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_previous_paragraph` | — |
| 5778–5785 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_next_paragraph` | — |
| 5786–5788 | 3 | — | &mut self | 0 | 0 | `on_stop_read_aloud` | — |
| 5789–5796 | 8 | — | &mut self | 0 | 0 | `on_toggle_read_aloud_follow` | — |
| 5798–5822 | 25 | — | &mut self | 5 | 1 | `plugin_transform_preflight` | — |
| 5824–5860 | 37 | — | &mut self | 2 | 1 | `open_plugin_command_picker_or_run` | — |
| 5862–5870 | 9 | — | &self | 0 | 0 | `active_document_file_name` | Full file name -- extension included -- of the document a plugin transform would run against. |
| 5872–5940 | 69 | — | &mut self | 6 | 4 | `reload_plugin_catalog` | — |
| 5942–5990 | 49 | — | &mut self | 3 | 2 | `run_plugin_command` | — |
| 5992–6099 | 108 | — | &mut self | 11 | 5 | `apply_plugin_result` | 1 await |
| 6101–6110 | 10 | — | &mut self | 1 | 1 | `record_plugin_fault` | — |
| 6112–6118 | 7 | — | &mut self | 1 | 1 | `cancel_transform_preview` | — |
| 6120–6159 | 40 | — | &mut self | 7 | 4 | `apply_transform_preview` | — |
| 6161–6615 | 455 | — | &mut self | 58 | 7 | `apply_event` | — |
| 6617–6689 | 73 | — | &mut self | 8 | 3 | `apply_reconciled_vault` | — |
| 6691–6707 | 17 | — | &self | 1 | 3 | `request_external_observation` | — |
| 6709–6732 | 24 | — | &self | 0 | 1 | `revalidate_active_document_on_activation` | Re-check the open document against disk when this window regains focus. |
| 6734–6782 | 49 | — | &mut self | 4 | 3 | `reload_document_preserving_view` | — |
| 6784–6818 | 35 | — | &self | 9 | 3 | `revalidate_loaded_documents_from_hints` | — |
| 6820–6913 | 94 | — | &mut self | 13 | 7 | `handle_external_deltas` | — |
| 6915–7126 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | — |
| 7128–7165 | 38 | — | &self | 2 | 4 | `expected_search_index_files` | — |
| 7167–7395 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | — |
| 7397–7432 | 36 | — | &mut self | 2 | 5 | `ensure_note_loaded` | — |
| 7434–7484 | 51 | — | &mut self | 6 | 2 | `navigate_to_file` | — |
| 7486–7489 | 4 | — | &mut self | 0 | 0 | `spawn_open_note` | — |
| 7491–7503 | 13 | — | &mut self | 0 | 0 | `open_empty_tab` | — |
| 7505–7536 | 32 | — | &mut self | 4 | 2 | `activate_tab_flow` | — |
| 7538–7576 | 39 | — | &mut self | 4 | 2 | `navigate_history` | — |
| 7578–7609 | 32 | — | &mut self | 3 | 2 | `capture_active_view_state` | — |
| 7611–7664 | 54 | — | &mut self | 5 | 1 | `capture_live_view_state_if_changed` | — |
| 7666–7714 | 49 | — | &mut self | 1 | 2 | `restore_active_view_state` | — |
| 7716–7746 | 31 | — | &mut self | 5 | 2 | `on_tree_click` | — |
| 7748–7761 | 14 | — | &mut self | 2 | 1 | `toggle_tree_folder` | — |
| 7763–7778 | 16 | — | &mut self | 3 | 2 | `on_tree_double_click` | — |
| 7780–7786 | 7 | — | &mut self | 0 | 0 | `open_context_menu` | — |
| 7788–7802 | 15 | — | &mut self | 1 | 1 | `open_tree_context_menu` | — |
| 7804–7835 | 32 | — | &mut self | 3 | 3 | `toggle_task_checkbox_at` | — |
| 7837–7876 | 40 | — | &mut self | 6 | 5 | `begin_editor_selection` | — |
| 7878–7915 | 38 | — | &mut self | 6 | 3 | `begin_editor_click_selection` | — |
| 7917–7939 | 23 | — | &mut self | 3 | 1 | `extend_editor_selection` | — |
| 7941–7944 | 4 | — | &mut self | 0 | 0 | `end_editor_selection` | — |
| 7946–7955 | 10 | — | &self | 0 | 0 | `editor_drag_autoscroll_velocity` | Signed pixels per autoscroll tick for a pointer at `pointer_y`, or `None` while the pointer |
| 7957–7996 | 40 | — | &mut self | 3 | 5 | `update_editor_drag_autoscroll` | 1 await · Start, retarget or stop the edge-autoscroll that belongs to the current drag-selection. |
| 7998–8032 | 35 | — | &mut self | 3 | 1 | `tick_editor_drag_autoscroll` | One autoscroll tick. Returns whether the task should keep running. |
| 8034–8036 | 3 | — | &mut self | 0 | 0 | `stop_editor_drag_autoscroll` | — |
| 8038–8057 | 20 | — | &mut self | 0 | 2 | `extend_editor_selection_to_pointer` | Extend the drag-selection to the row under `pointer`, falling back to the closest painted row |
| 8059–8370 | 312 | — | &mut self | 53 | 5 | `on_key_down` | — |
| 8372–8390 | 19 | — | &self | 0 | 0 | `editor_accepts_platform_input` | — |
| 8392–8399 | 8 | — | &mut self | 1 | 1 | `finish_ime_composition` | — |
| 8401–8417 | 17 | — | &mut self | 2 | 1 | `rebase_spellcheck_cache_after_edit` | — |
| 8419–8443 | 25 | — | &mut self | 0 | 0 | `platform_edit_applied` | — |
| 8445–8462 | 18 | — | &mut self | 1 | 1 | `capture_edit_scroll_anchor` | Remember the content the viewport's top edge is over, so the next frame can put it back. |
| 8464–8481 | 18 | — | &mut self | 1 | 1 | `sync_reveal_to_active_cursor` | — |
| 8483–8503 | 21 | — | &mut self | 0 | 1 | `queue_active_caret_reveal_after_layout` | — |
| 8505–8512 | 8 | — | &mut self | 0 | 0 | `cancel_pending_caret_reveal` | — |
| 8514–8553 | 40 | — | &self | 1 | 1 | `active_caret_is_far_offscreen` | — |
| 8555–8599 | 45 | — | &mut self | 4 | 7 | `animate_far_offscreen_enter_to_caret` | 1 await |
| 8601–8611 | 11 | — | &mut self | 0 | 0 | `ensure_active_caret_visible` | Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready |
| 8613–8621 | 9 | — | &mut self | 0 | 0 | `ensure_active_caret_visible_after_edit` | Deferred finish for an edit-driven reveal. |
| 8623–8724 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | — |
| 8726–8799 | 74 | — | &mut self | 4 | 4 | `move_vertical_caret_visual` | Move the caret by one *shaped visual row*, rather than one source line. The cache is |
| 8801–8817 | 17 | — | &mut self | 2 | 3 | `begin_rename_selected` | — |
| 8819–8858 | 40 | — | &mut self | 3 | 2 | `begin_rename_on` | — |
| 8860–8982 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | — |
| 8984–8993 | 10 | — | &self | 0 | 1 | `copy_rename_selection` | — |
| 8995–9005 | 11 | — | &mut self | 0 | 3 | `cut_rename_selection` | — |
| 9007–9017 | 11 | — | &mut self | 0 | 1 | `paste_rename_clipboard` | — |
| 9019–9026 | 8 | — | &mut self | 0 | 1 | `select_all_rename` | — |
| 9028–9064 | 37 | — | &self | 6 | 7 | `default_rename_stem` | — |
| 9066–9096 | 31 | — | &mut self | 2 | 1 | `focus_editor_body_start` | Put the caret at the start of the note body and bring the viewport with it. |
| 9098–9192 | 95 | — | &mut self | 10 | 2 | `commit_rename` | — |
| 9194–9267 | 74 | — | &mut self | 6 | 5 | `begin_file_operation` | — |
| 9269–9283 | 15 | — | &mut self | 2 | 2 | `advance_pending_file_operation` | — |
| 9285–9295 | 11 | — | &mut self | 1 | 1 | `cancel_pending_file_operation_for` | — |
| 9297–9316 | 20 | — | &mut self | 0 | 1 | `arm_pending_rename_preview` | Arm the optimistic name a rename shows until its reconcile lands. |
| 9318–9431 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | — |
| 9433–9468 | 36 | — | &mut self | 3 | 1 | `dispatch_git_rename_operation` | — |
| 9470–9483 | 14 | — | &mut self | 1 | 5 | `begin_move` | 1 await |
| 9485–9523 | 39 | — | &mut self | 3 | 3 | `finish_move_destination` | — |
| 9525–9546 | 22 | — | &mut self | 0 | 1 | `begin_trash` | — |
| 9548–9563 | 16 | — | &mut self | 1 | 2 | `reveal_in_file_manager` | — |
| 9565–9574 | 10 | — | &mut self | 0 | 0 | `on_rename_selected` | — |
| 9576–9587 | 12 | — | &mut self | 3 | 1 | `handle_search_key` | — |
| 9589–9659 | 71 | — | &mut self | 14 | 2 | `handle_global_search_key` | — |
| 9661–9663 | 3 | — | &self | 0 | 0 | `vault_switcher_accepts_platform_input` | — |
| 9665–9671 | 7 | — | &self | 1 | 1 | `normalized_vault_switcher_utf16_range` | — |
| 9673–9685 | 13 | — | &self | 1 | 2 | `vault_switcher_caret_utf16` | — |
| 9687–9694 | 8 | — | &mut self | 0 | 0 | `set_vault_switcher_selection` | — |
| 9696–9743 | 48 | — | &mut self | 4 | 2 | `replace_vault_switcher_text` | — |
| 9745–9839 | 95 | — | &mut self | 16 | 9 | `handle_vault_switcher_key` | — |
| 9841–9843 | 3 | — | &self | 0 | 0 | `search_accepts_platform_input` | — |
| 9845–9854 | 10 | — | &self | 0 | 0 | `search_captures_keyboard` | Whether the search surface currently owns the keyboard. |
| 9856–9862 | 7 | — | &self | 1 | 1 | `normalized_search_input_utf16_range` | — |
| 9864–9876 | 13 | — | &self | 1 | 2 | `search_input_caret_utf16` | — |
| 9878–9885 | 8 | — | &mut self | 0 | 0 | `set_search_input_selection` | — |
| 9887–9910 | 24 | — | &self | 2 | 2 | `search_input_utf16_for_point` | — |
| 9912–9953 | 42 | — | &mut self | 4 | 6 | `begin_search_input_pointer` | — |
| 9955–9962 | 8 | — | &self | 0 | 0 | `search_input_word_utf16` | The UTF-16 range of the word under `caret_utf16` in the sidebar search field. |
| 9964–9984 | 21 | — | &mut self | 2 | 1 | `update_search_input_drag` | Extend the sidebar search selection while the left button is held. |
| 9986–9988 | 3 | — | &mut self | 0 | 0 | `end_search_input_drag` | — |
| 10002–10008 | 7 | — | &self | 2 | 1 | `filter_field` | The field `target` names. |
| 10010–10015 | 6 | — | &mut self | 2 | 1 | `filter_field_mut` | — |
| 10017–10026 | 10 | — | &self | 0 | 1 | `active_filter_target` | Which filter owns the keyboard, if either. |
| 10028–10030 | 3 | — | &self | 0 | 0 | `filter_accepts_platform_input` | — |
| 10032–10042 | 11 | — | &self | 0 | 0 | `sidebar_filter_folded` | The sidebar filter's query in the one form both sidebar views compare against: trimmed and |
| 10044–10047 | 4 | — | &self | 0 | 0 | `filter_bounds_for` | Where `target`'s text was painted, for point-to-offset mapping. |
| 10049–10083 | 35 | — | &self | 2 | 2 | `filter_utf16_for_point` | The UTF-16 offset under `point` in `target`'s field, by walking the query at the size it was |
| 10085–10100 | 16 | — | &mut self | 1 | 1 | `focus_filter` | Give one filter the keyboard and take it away from every other text surface. |
| 10102–10111 | 10 | — | &mut self | 1 | 1 | `release_filter_fields` | Take the keyboard away from both filter fields. |
| 10113–10154 | 42 | — | &mut self | 4 | 6 | `begin_filter_pointer` | — |
| 10156–10178 | 23 | — | &mut self | 2 | 1 | `update_filter_drag` | Extend `target`'s selection while the left button is held. |
| 10180–10182 | 3 | — | &mut self | 0 | 0 | `end_filter_drag` | — |
| 10184–10186 | 3 | — | &mut self | 0 | 0 | `move_filter_caret` | — |
| 10188–10191 | 4 | — | &mut self | 0 | 0 | `move_filter_caret_to_edge` | — |
| 10193–10205 | 13 | — | &mut self | 0 | 0 | `replace_filter_text` | — |
| 10207–10213 | 7 | — | &mut self | 1 | 1 | `delete_filter_text` | — |
| 10215–10222 | 8 | — | &mut self | 1 | 1 | `clear_filter` | The cross on the right of a field: empty it, keep the keyboard. |
| 10224–10273 | 50 | — | &mut self | 10 | 2 | `handle_filter_key` | — |
| 10275–10281 | 7 | — | &self | 0 | 1 | `copy_filter_selection` | — |
| 10283–10290 | 8 | — | &mut self | 0 | 1 | `cut_filter_selection` | — |
| 10292–10300 | 9 | — | &mut self | 1 | 1 | `paste_filter_clipboard` | — |
| 10302–10305 | 4 | — | &mut self | 0 | 0 | `select_all_filter` | — |
| 10307–10324 | 18 | — | &self | 1 | 3 | `search_input_adjacent_caret_utf16` | — |
| 10326–10350 | 25 | — | &mut self | 5 | 3 | `move_search_input_caret` | — |
| 10352–10367 | 16 | — | &mut self | 3 | 2 | `move_search_input_caret_to_edge` | — |
| 10369–10385 | 17 | — | &mut self | 3 | 2 | `search_query_mutated` | — |
| 10387–10397 | 11 | — | &mut self | 2 | 2 | `apply_search_input_history` | — |
| 10399–10450 | 52 | — | &mut self | 5 | 3 | `replace_search_input_text` | — |
| 10452–10470 | 19 | — | &mut self | 2 | 3 | `delete_search_input_text` | — |
| 10472–10582 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | — |
| 10584–10590 | 7 | — | &self | 3 | 1 | `current_search_len` | — |
| 10592–10611 | 20 | — | &mut self | 2 | 1 | `move_global_search_selection` | Move the sidebar search selection by `delta`, loading the page it lands on. |
| 10613–10632 | 20 | — | &mut self | 0 | 0 | `close_spotlight` | — |
| 10634–10644 | 11 | — | &mut self | 0 | 0 | `invalidate_search_dispatch` | — |
| 10646–10659 | 14 | — | &mut self | 3 | 2 | `search_as_typed` | — |
| 10661–10675 | 15 | — | &mut self | 3 | 2 | `accept_search_suggestion` | — |
| 10677–10693 | 17 | — | &mut self | 3 | 2 | `search_options_changed` | — |
| 10695–10700 | 6 | — | &mut self | 0 | 0 | `toggle_loose_search` | — |
| 10702–10705 | 4 | — | &mut self | 0 | 0 | `toggle_regex_search` | — |
| 10707–10710 | 4 | — | &mut self | 0 | 0 | `toggle_search_case` | — |
| 10712–10715 | 4 | — | &mut self | 0 | 0 | `toggle_search_whole_word` | — |
| 10717–10726 | 10 | — | &self | 0 | 0 | `is_temporary_workspace` | Whether this window's workspace is InkVault's managed Temporary-files workspace. |
| 10728–10764 | 37 | — | &self | 0 | 4 | `external_entry_statuses` | The managed external entries as `path -> (effective status, virtual display name)`. |
| 10766–10799 | 34 | — | &mut self | 4 | 2 | `reobserve_external_existence_if_stale` | Re-check that the mirrors and their external sources still exist, at most once per `floor`. |
| 10801–10807 | 7 | — | &self | 0 | 1 | `external_display_name_for_path` | — |
| 10809–10813 | 5 | — | &self | 0 | 0 | `display_name_for_path` | — |
| 10815–10826 | 12 | — | &self | 0 | 3 | `document_language_for_path` | — |
| 10828–10833 | 6 | — | &self | 0 | 1 | `display_name_for_search_path` | — |
| 10835–10845 | 11 | — | &self | 1 | 2 | `display_path_item_detail` | — |
| 10847–10882 | 36 | — | &mut self | 3 | 3 | `refresh_external_quick_open_items` | — |
| 10884–11034 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | — |
| 11036–11078 | 43 | — | &mut self | 5 | 2 | `refresh_global_search_fast` | — |
| 11080–11088 | 9 | — | &mut self | 0 | 0 | `enter_spotlight_scope` | — |
| 11090–11118 | 29 | — | &mut self | 0 | 1 | `enter_current_file_spotlight_scope` | — |
| 11120–11129 | 10 | — | &mut self | 0 | 0 | `leave_spotlight_scope` | — |
| 11131–11169 | 39 | — | &mut self | 11 | 2 | `execute_spotlight_command` | — |
| 11171–11283 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | — |
| 11285–11334 | 50 | — | &mut self | 3 | 3 | `apply_pending_search_jump` | — |
| 11336–11465 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | — |
| 11467–11605 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | — |
| 11607–11652 | 46 | — | &mut self | 3 | 2 | `maybe_dispatch_search_highlights` | — |
| 11654–11681 | 28 | — | &mut self | 2 | 1 | `apply_search_highlight_result` | — |
| 11683–11691 | 9 | — | &mut self | 0 | 0 | `clear_spellcheck_pass` | Forget the last spell-check pass: its misspelled ranges and the corrections it warmed. |
| 11693–11753 | 61 | — | &mut self | 5 | 2 | `maybe_dispatch_spellcheck` | — |
| 11755–11796 | 42 | — | &mut self | 5 | 2 | `apply_spellcheck_result` | — |
| 11798–11812 | 15 | — | &self | 0 | 0 | `active_caret_popup_anchor` | — |
| 11814–11854 | 41 | — | &self | 3 | 2 | `spell_suggestion_request_at` | Build a suggestion request for the misspelled range containing `offset`. |
| 11856–11888 | 33 | — | &mut self | 1 | 1 | `request_spell_suggestions` | — |
| 11890–11923 | 34 | — | &mut self | 1 | 1 | `request_context_menu_spelling` | Attach the corrections for the misspelled word under the pointer to the open editor context |
| 11925–11932 | 8 | — | &mut self | 0 | 0 | `apply_spell_suggestion_result` | Route one worker answer to the surface that asked for it. |
| 11934–11988 | 55 | — | &mut self | 5 | 3 | `apply_spell_popup_result` | Deliver a suggestion answer to the caret-anchored `Alt+Enter` popup. |
| 11990–12008 | 19 | — | &mut self | 0 | 1 | `apply_selected_spell_suggestion` | — |
| 12010–12031 | 22 | — | &mut self | 0 | 1 | `apply_context_menu_spelling` | Apply one correction chosen from the editor's right-click menu. |
| 12033–12072 | 40 | — | &mut self | 4 | 1 | `replace_spelling` | Replace `word` at `source_range` with `replacement`, refusing a stale target. |
| 12074–12107 | 34 | — | &mut self | 7 | 3 | `handle_spell_suggestion_key` | — |
| 12109–12118 | 10 | — | &mut self | 0 | 0 | `clear_search_highlights` | — |
| 12120–12129 | 10 | — | &mut self | 0 | 0 | `open_find_in_file` | — |
| 12131–12142 | 12 | — | &mut self | 0 | 0 | `open_find_replace` | `Cmd+Alt+F`: open the bar with the replace row expanded. |
| 12144–12150 | 7 | — | &mut self | 1 | 1 | `toggle_find_replace_row` | — |
| 12152–12162 | 11 | — | &mut self | 1 | 1 | `close_find_in_file` | — |
| 12164–12177 | 14 | — | &mut self | 0 | 0 | `find_query_mutated` | A query edit invalidates the match set. A replacement edit does not: the replacement text |
| 12179–12234 | 56 | — | &mut self | 14 | 4 | `handle_find_key` | — |
| 12236–12266 | 31 | — | &mut self | 1 | 1 | `replace_active_find_match` | Replace the active match with the replacement text, as one undoable step. |
| 12268–12325 | 58 | — | &mut self | 5 | 2 | `replace_active_find_match_and_navigate` | Replace the active match and step to the neighbouring one. |
| 12327–12332 | 6 | — | &self | 0 | 0 | `caret_offset_after_edit` | The active document's caret offset, for anchoring a reveal on the text an edit just wrote. |
| 12334–12356 | 23 | — | &mut self | 2 | 1 | `replace_all_find_matches` | Replace every match in the current match set, as one undoable step. |
| 12358–12381 | 24 | — | &self | 0 | 1 | `find_replacement_edits` | The edits that applying the replacement template to `ranges` would produce. |
| 12383–12485 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | Apply the replacement template to `ranges` as one transaction on the active document, |
| 12487–12491 | 5 | — | &self | 0 | 0 | `find_accepts_platform_input` | Whether a keystroke or a paste in this bar belongs to the find fields rather than the note. |
| 12493–12513 | 21 | — | &self | 0 | 0 | `find_match_set_is_live_for` | Whether the find bar's match set is still a statement about the note on screen. |
| 12515–12525 | 11 | — | &self | 0 | 1 | `find_match_set_is_live` | [`Self::find_match_set_is_live_for`] against the live document and revision. |
| 12527–12540 | 14 | — | &self | 1 | 2 | `live_find_matches` | The find bar's match set, but only while it is still a statement about the note on screen. |
| 12542–12556 | 15 | — | &mut self | 1 | 1 | `paste_find_clipboard` | Paste into whichever find field has focus. |
| 12558–12565 | 8 | — | &mut self | 0 | 1 | `copy_find_selection` | Copy the focused find field's selection, if any. |
| 12567–12579 | 13 | — | &mut self | 1 | 1 | `cut_find_selection` | Cut the focused find field's selection, if any. |
| 12581–12588 | 8 | — | &mut self | 1 | 1 | `select_all_find` | `Cmd+A` inside the find bar selects the focused field's text, never the note's. |
| 12590–12597 | 8 | — | &mut self | 1 | 1 | `insert_find_text` | Insert `text` at the focused find field's caret. |
| 12599–12622 | 24 | — | &mut self | 3 | 2 | `replace_find_text` | Platform text replacement (typing, paste, IME) into the focused find field. |
| 12624–12637 | 14 | — | &mut self | 1 | 1 | `set_find_options` | — |
| 12639–12672 | 34 | — | &mut self | 3 | 2 | `maybe_dispatch_find` | — |
| 12674–12736 | 63 | — | &mut self | 7 | 3 | `apply_find_result` | — |
| 12738–12760 | 23 | — | &self | 2 | 2 | `resolve_find_reveal_anchor` | Resolve a [`FindRevealAnchor`] against the match set that just arrived. |
| 12762–12775 | 14 | — | &mut self | 0 | 0 | `clear_find_results` | — |
| 12777–12827 | 51 | — | &mut self | 6 | 3 | `navigate_find_match` | Step the active match one position and show it. |
| 12829–12846 | 18 | — | &mut self | 1 | 1 | `reveal_find_match` | The `Find` control: show the match the counter already names. |
| 12848–12852 | 5 | — | &mut self | 0 | 0 | `toggle_find_bar_width` | Toggle the bar between its standard width and the full width of the editor. |
| 12854–12893 | 40 | — | &mut self | 1 | 1 | `scroll_to_active_find_match` | Bring the active match into view, and leave the viewport alone when it is already there. |
| 12895–12920 | 26 | — | &mut self | 1 | 1 | `reveal_editor_source_offset` | Bring `offset` into view, centred, unless the row it sits on is already on screen. |
| 12922–12943 | 22 | — | &self | 0 | 1 | `editor_source_line_is_on_screen` | Whether the block holding `source_line` is inside the editor viewport, whole. |
| 12945–12999 | 55 | — | &mut self | 6 | 4 | `open_link_at` | Activate the link under `offset`, returning whether there was a link there at all. |
| 13001–13014 | 14 | — | &mut self | 1 | 1 | `on_open_link` | — |
| 13016–13018 | 3 | — | &mut self | 0 | 0 | `on_find_in_file` | — |
| 13020–13033 | 14 | — | &mut self | 1 | 2 | `on_toggle_find_replace` | — |
| 13035–13037 | 3 | — | &mut self | 0 | 0 | `on_open_settings` | — |
| 13039–13046 | 8 | — | &mut self | 0 | 0 | `on_open_vault_manager` | — |
| 13048–13052 | 5 | — | &mut self | 1 | 1 | `on_zoom_in` | — |
| 13054–13058 | 5 | — | &mut self | 1 | 1 | `on_zoom_out` | — |
| 13060–13064 | 5 | — | &mut self | 1 | 1 | `on_zoom_reset` | — |
| 13066–13096 | 31 | — | &self | 0 | 0 | `zoom_shortcut_targets_editor` | Whether `Cmd`+`=` / `-` / `0` is meant for the note text rather than the application shell. |
| 13098–13106 | 9 | — | &mut self | 0 | 0 | `step_editor_font_size` | Resize the note text by `delta` points. |
| 13108–13123 | 16 | — | &mut self | 1 | 1 | `set_editor_font_size` | — |
| 13125–13144 | 20 | — | &mut self | 1 | 2 | `toggle_reading_mode` | — |
| 13146–13162 | 17 | — | &mut self | 1 | 2 | `toggle_show_markdown_source` | — |
| 13164–13185 | 22 | — | &mut self | 1 | 2 | `toggle_read_only_mode` | Turn the global read-only lock on or off. |
| 13187–13200 | 14 | — | &mut self | 1 | 2 | `toggle_editor_width_mode` | — |
| 13202–13213 | 12 | — | &self | 0 | 0 | `editor_is_read_only` | Whether the editor refuses every change right now. |
| 13215–13227 | 13 | — | — | 0 | 1 | `keystroke_attempts_edit` | — |
| 13229–13245 | 17 | — | &mut self | 2 | 3 | `show_read_only_edit_notice` | The alert shown when a change is refused because the editor is locked. |
| 13247–13275 | 29 | — | &mut self | 4 | 3 | `step_git_history_preview` | — |
| 13277–13285 | 9 | — | &mut self | 0 | 0 | `reset_minimap_for_navigation` | — |
| 13287–13309 | 23 | — | &mut self | 2 | 2 | `apply_minimap_result` | — |
| 13311–13390 | 80 | — | &mut self | 9 | 3 | `maybe_dispatch_minimap` | — |
| 13392–13398 | 7 | — | &self | 0 | 0 | `minimap_effective_max_columns` | — |
| 13400–13421 | 22 | — | &self | 4 | 4 | `minimap_should_reserve` | — |
| 13423–13501 | 79 | — | &self | 2 | 1 | `minimap_viewport_rows` | The minimap band's rows: `(the row the viewport starts at, how many rows the viewport shows)`. |
| 13503–13515 | 13 | — | &self | 0 | 2 | `minimap_scroll_progress` | The editor scrollbar's own progress -- `0.0` at the top of the note, `1.0` at its bottom. |
| 13517–13528 | 12 | — | &self | 0 | 0 | `minimap_bottom_padding_units` | The editor's own bottom padding, in editor body rows. |
| 13530–13548 | 19 | — | &mut self | 1 | 1 | `scroll_editor_to_source_line` | — |
| 13550–13571 | 22 | — | &mut self | 1 | 1 | `scroll_editor_to_list_offset` | Put `offset` at the top of the viewport, exactly — block and pixel offset into that block. |
| 13573–13601 | 29 | — | &mut self | 0 | 0 | `scroll_editor_to_source_line_centred` | Scroll so the hit lands in the middle of the viewport rather than at its top edge. |
| 13603–13628 | 26 | — | &self | 1 | 1 | `centred_scroll_row_offset` | How much the centred pull-up has to be shortened so the hit's own **row** lands in the middle. |
| 13630–13644 | 15 | — | &self | 1 | 1 | `centre_editor_list_on_top` | Pull the viewport up by half its own height, so the row at its top edge lands in the middle. |
| 13646–13688 | 43 | — | &self | 1 | 1 | `editor_row_offset_in_block` | How far the visual row holding `offset` sits below the top of the block it is in, in pixels. |
| 13690–13711 | 22 | — | &self | 1 | 1 | `editor_block_for_offset` | The block that presents the source byte `offset`, and the source line the list addresses it |
| 13713–13718 | 6 | — | &mut self | 0 | 0 | `sync_editor_top_anchor` | Re-read the viewport's top row after a scroll moved it behind the anchor's back. |
| 13720–13731 | 12 | — | &mut self | 0 | 0 | `cancel_editor_scroll_tween` | Drop any in-flight editor scroll animation. |
| 13733–13744 | 12 | — | &mut self | 0 | 0 | `request_animated_editor_scroll` | Queue an animated move of the editor viewport to `target_source_line`. |
| 13746–13773 | 28 | — | &mut self | 1 | 1 | `request_animated_editor_scroll_to_offset` | Queue an animated move that lands `target` at the top of the viewport, exactly. |
| 13775–13783 | 9 | — | &mut self | 0 | 0 | `request_animated_editor_scroll_centred` | Queue an animated move that lands `target_source_line` in the middle of the viewport, with |
| 13785–13802 | 18 | — | &mut self | 1 | 1 | `request_editor_scroll_tween` | — |
| 13804–13882 | 79 | — | &mut self | 8 | 8 | `start_pending_editor_scroll_tween` | 1 await · Start the tween queued by [`Self::request_animated_editor_scroll`], if there is one. |
| 13884–13910 | 27 | — | &mut self | 2 | 2 | `scroll_editor_from_minimap_wheel` | — |
| 13912–13978 | 67 | — | &mut self | 2 | 1 | `page_editor_viewport` | Move the editor by one page — the step a reader expects from `PageUp`/`PageDown`. |
| 13980–13996 | 17 | — | &self | 0 | 1 | `editor_page_row_height` | The height of one line of body text, in pixels. |
| 13998–14015 | 18 | — | &self | 0 | 0 | `editor_page_metric_row_height` | The settings-derived estimate of one line's height, in pixels. |
| 14017–14038 | 22 | — | &self | 3 | 2 | `editor_measured_row_height` | The most common height among the item boxes the previous frame painted, in pixels. |
| 14040–14043 | 4 | — | &self | 0 | 0 | `editor_page_overlap_px` | How much of the previous screen a page turn keeps on screen, in pixels. |
| 14045–14053 | 9 | — | &self | 0 | 0 | `editor_page_step_px` | One page, in pixels: the distance the viewport top travels on a page turn. |
| 14055–14085 | 31 | — | &self | 1 | 1 | `editor_page_path` | The straight pixel line this turn travels, or `None` when it has no measured travel to make. |
| 14087–14098 | 12 | — | &self | 0 | 2 | `editor_pointer_rows_are_current` | Whether `editor_pointer_rows` describes the screen the reader is looking at. |
| 14100–14136 | 37 | — | &self | 4 | 3 | `editor_page_target` | The position one page away in `direction` (`> 0` is down), or `None` when there is no move. |
| 14138–14164 | 27 | — | &self | 1 | 1 | `editor_page_down_target` | The page down target: one screen on from the reader, as a content distance. |
| 14166–14203 | 38 | — | &self | 2 | 2 | `editor_page_metric_target` | A page step in the line metric, for when there is no measured frame to step from. |
| 14205–14221 | 17 | — | &self | 1 | 3 | `editor_page_base_line` | The source line the viewport top is on, for a step that has no measured frame to read. |
| 14223–14232 | 10 | — | &self | 0 | 2 | `editor_page_anchor_is_current` | Whether the last remembered page position is where the reader is. |
| 14234–14250 | 17 | — | &self | 1 | 1 | `editor_page_remembered_target` | The remembered position one page up, if the history still describes where the reader is. |
| 14252–14297 | 46 | — | &mut self | 6 | 3 | `record_editor_page_target` | Record where a page turn is taking the reader, so the way back is a position and not a guess. |
| 14299–14309 | 11 | — | &self | 0 | 1 | `editor_page_history_is_stale` | Whether the page history was built against geometry that no longer exists. |
| 14311–14328 | 18 | — | &mut self | 2 | 1 | `settle_editor_page_history` | Settle the page history once the turn in flight has landed. |
| 14330–14352 | 23 | — | &self | 2 | 1 | `editor_page_controls_enabled` | Which of the page controls can still move the viewport — the pair's enabled state. |
| 14354–14362 | 9 | — | &self | 0 | 0 | `minimap_band_scale` | The band's share of the panel, `H_slider / H_view`, from the one geometry the painter uses. |
| 14364–14377 | 14 | — | &self | 0 | 0 | `scrollbar_track_progress` | The scroll progress a press at `click_fraction` of a scrollbar-height column asks for. |
| 14379–14393 | 15 | — | &self | 0 | 0 | `minimap_band_geometry` | `(panel rows, the scrollbar's progress, band rows, map offset rows)` -- the one geometry. |
| 14395–14399 | 5 | — | &self | 0 | 1 | `minimap_total_rows` | — |
| 14401–14405 | 5 | — | &self | 0 | 1 | `minimap_pointer_ratio` | — |
| 14407–14461 | 55 | — | &mut self | 3 | 4 | `begin_minimap_gesture` | — |
| 14463–14507 | 45 | — | &mut self | 4 | 1 | `update_minimap_drag` | — |
| 14509–14523 | 15 | — | &mut self | 1 | 1 | `finish_minimap_gesture` | — |
| 14525–14534 | 10 | — | &self | 0 | 3 | `editor_is_historical_preview` | — |
| 14536–14563 | 28 | — | &self | 1 | 2 | `live_position_for_historical_offset` | — |
| 14565–14578 | 14 | — | &self | 2 | 2 | `current_editor_top_source_line` | — |
| 14580–14599 | 20 | — | &mut self | 1 | 1 | `close_git_preview` | — |
| 14601–14619 | 19 | — | &mut self | 0 | 0 | `reset_git_view_for_navigation` | — |
| 14621–14626 | 6 | — | &mut self | 1 | 1 | `schedule_git_status_refresh` | — |
| 14628–14668 | 41 | — | &mut self | 5 | 2 | `maybe_dispatch_git_changes` | — |
| 14670–14696 | 27 | — | &mut self | 3 | 2 | `maybe_auto_commit_git` | — |
| 14698–14722 | 25 | — | &mut self | 3 | 3 | `set_git_change_staged` | — |
| 14724–14743 | 20 | — | &mut self | 2 | 1 | `commit_git_staged` | — |
| 14745–14764 | 20 | — | &mut self | 2 | 1 | `commit_git_all` | — |
| 14766–14792 | 27 | — | &mut self | 2 | 1 | `commit_git_change` | — |
| 14794–14842 | 49 | — | &mut self | 5 | 2 | `maybe_dispatch_git_status` | — |
| 14844–15221 | 378 | — | &mut self | 51 | 8 | `apply_git_result` | — |
| 15223–15244 | 22 | — | &mut self | 2 | 1 | `initialize_git_repo` | — |
| 15246–15261 | 16 | — | &mut self | 1 | 1 | `restore_git_rename_edit` | — |
| 15263–15288 | 26 | — | &mut self | 1 | 2 | `dispatch_git_commit` | — |
| 15290–15342 | 53 | — | &mut self | 5 | 2 | `request_git_commit` | — |
| 15344–15366 | 23 | — | &mut self | 2 | 2 | `advance_pending_git_commit` | — |
| 15368–15409 | 42 | — | &mut self | 5 | 3 | `request_git_history` | — |
| 15411–15420 | 10 | — | &mut self | 1 | 2 | `toggle_git_history` | — |
| 15422–15471 | 50 | — | &mut self | 2 | 3 | `request_git_preview` | — |
| 15473–15530 | 58 | — | &mut self | 3 | 3 | `restore_git_preview` | — |
| 15532–15553 | 22 | — | &mut self | 2 | 2 | `maybe_autosave` | — |
| 15555–15604 | 50 | — | &mut self | 2 | 2 | `queue_save` | — |
| 15606–15884 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | — |
| 15886–15977 | 92 | — | &mut self | 9 | 4 | `request_vault_switch` | — |
| 15979–15993 | 15 | — | &mut self | 2 | 2 | `advance_pending_vault_switch` | — |
| 15995–16005 | 11 | — | &mut self | 1 | 1 | `cancel_pending_vault_switch_for` | — |
| 16007–16081 | 75 | — | &mut self | 4 | 7 | `spawn_workspace_switch` | 1 await |
| 16083–16096 | 14 | — | &mut self | 1 | 5 | `begin_open_vault` | 1 await |
| 16098–16100 | 3 | — | &mut self | 0 | 0 | `on_open_vault` | — |
| 16102–16122 | 21 | — | &mut self | 3 | 2 | `ensure_manual_tree_order_seeded` | — |
| 16124–16144 | 21 | — | &mut self | 3 | 2 | `ensure_manual_flat_file_order_seeded` | — |
| 16146–16184 | 39 | — | &mut self | 6 | 2 | `rewrite_vault_metadata_path_prefix` | — |
| 16186–16215 | 30 | — | &mut self | 3 | 2 | `remove_vault_metadata_path_prefix` | — |
| 16217–16269 | 53 | — | &mut self | 1 | 5 | `place_manual_tree_path_after` | — |
| 16271–16305 | 35 | — | &mut self | 2 | 3 | `place_manual_flat_file_path_after` | — |
| 16307–16333 | 27 | — | &mut self | 4 | 4 | `reconcile_manual_created_paths` | — |
| 16335–16347 | 13 | — | &mut self | 0 | 0 | `begin_tree_drag_candidate` | — |
| 16349–16365 | 17 | — | &mut self | 3 | 1 | `update_tree_drag` | — |
| 16367–16467 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | — |
| 16469–16477 | 9 | — | &mut self | 2 | 1 | `persist_vault_metadata` | — |
| 16479–16505 | 27 | — | &mut self | 0 | 3 | `persist_vault_presentation` | — |
| 16507–16517 | 11 | — | &mut self | 1 | 1 | `persist_app_settings` | — |
| 16519–16527 | 9 | — | &mut self | 1 | 1 | `set_sidebar_visible` | — |
| 16529–16544 | 16 | — | &mut self | 1 | 1 | `show_file_tree` | — |
| 16546–16552 | 7 | — | &mut self | 0 | 0 | `show_flat_files` | — |
| 16554–16578 | 25 | — | &mut self | 3 | 2 | `enter_sidebar_file_view` | What showing a file panel means for the list's scroll: follow centres, otherwise the reader's |
| 16580–16589 | 10 | — | &mut self | 1 | 1 | `show_git_changes` | — |
| 16591–16623 | 33 | — | &mut self | 4 | 3 | `set_sidebar_sort` | — |
| 16625–16627 | 3 | — | &mut self | 0 | 0 | `toggle_sidebar` | — |
| 16629–16636 | 8 | — | &mut self | 0 | 0 | `on_toggle_editor_focus` | — |
| 16638–16640 | 3 | — | &mut self | 0 | 0 | `on_toggle_sidebar` | — |
| 16642–16658 | 17 | — | &mut self | 1 | 1 | `toggle_vault_switcher` | — |
| 16660–16704 | 45 | — | &mut self | 2 | 5 | `begin_file_tooltip` | 1 await |
| 16706–16727 | 22 | — | &mut self | 1 | 1 | `attach_file_tooltip_preview` | Attach a hover preview to the tooltip `generation` belongs to. |
| 16729–16744 | 16 | — | &mut self | 2 | 1 | `end_file_tooltip` | — |
| 16746–16794 | 49 | — | &mut self | 0 | 4 | `begin_search_result_tooltip` | 1 await · Show the hover card for a sidebar search result. |
| 16796–16922 | 127 | — | &self | 8 | 5 | `render_file_tooltip_overlay` | — |
| 16924–16933 | 10 | — | &mut self | 1 | 1 | `close_vault_switcher` | — |
| 16935–16942 | 8 | — | &mut self | 0 | 0 | `open_known_vault` | — |
| 16944–16957 | 14 | — | &mut self | 0 | 4 | `open_vault_manager` | — |
| 16959–16984 | 26 | — | &mut self | 1 | 4 | `open_settings` | — |
| 16986–16992 | 7 | — | &mut self | 1 | 1 | `close_settings` | — |
| 16994–16997 | 4 | — | &mut self | 0 | 0 | `begin_sidebar_resize` | — |
| 16999–17009 | 11 | — | &self | 0 | 0 | `sidebar_resize_owns_cursor` | True while the sidebar resize affordance owns the pointer cursor: the pointer is inside the |
| 17011–17023 | 13 | — | &mut self | 2 | 1 | `update_sidebar_resize` | — |
| 17025–17032 | 8 | — | &mut self | 1 | 1 | `end_sidebar_resize` | — |
| 17034–17043 | 10 | — | &self | 0 | 0 | `right_pane_visible` | Whether the right pane is showing. |
| 17045–17047 | 3 | — | &mut self | 0 | 0 | `toggle_right_pane` | — |
| 17049–17067 | 19 | — | &mut self | 2 | 2 | `set_right_pane_visible` | — |
| 17069–17076 | 8 | — | &mut self | 0 | 0 | `request_outline_center` | Ask the outline to bring the caret's heading into the middle of the pane. |
| 17078–17092 | 15 | — | &mut self | 1 | 1 | `set_right_pane_mode` | Switch the pane's mode. |
| 17094–17102 | 9 | — | &mut self | 0 | 0 | `begin_right_pane_resize` | — |
| 17104–17108 | 5 | — | &self | 0 | 0 | `right_pane_resize_owns_cursor` | See `sidebar_resize_owns_cursor` — the pane's band straddles the seam, so half of it lies over |
| 17110–17124 | 15 | — | &mut self | 2 | 1 | `update_right_pane_resize` | — |
| 17126–17134 | 9 | — | &mut self | 1 | 1 | `end_right_pane_resize` | — |
| 17136–17146 | 11 | — | &self | 0 | 0 | `editor_scrollbar_row_height` | The row height the editor's scrollbar geometry is expressed in. |
| 17148–17160 | 13 | — | &self | 0 | 0 | `editor_block_line_height` | One source line of `block_index` as that block **really paints it**, in pixels. |
| 17162–17173 | 12 | — | &self | 0 | 1 | `editor_block_line_metric` | The line height the scrollbar's two directions must agree on for `block_index`: the block's |
| 17175–17184 | 10 | — | &self | 0 | 1 | `editor_scroll_owned_by_hand` | Whether a hand is dragging the editor's scroll right now — the editor's own thumb, or the |
| 17186–17193 | 8 | — | &self | 1 | 2 | `editor_position_authority` | Which source should name the editor viewport's top in this frame's scrollbar geometry. |
| 17195–17257 | 63 | — | &self | 3 | 4 | `editor_scrollbar_units` | — |
| 17259–17338 | 80 | — | &self | 8 | 3 | `editor_scrollbar_observed_units` | — |
| 17340–17422 | 83 | — | &self | 3 | 3 | `editor_scrollbar_target_offset` | — |
| 17424–17569 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | Returns `(origin_y, viewport_height, visible_fraction, progress)`. |
| 17571–17593 | 23 | — | &mut self | 0 | 1 | `begin_scrollbar_drag` | — |
| 17595–17625 | 31 | — | &mut self | 1 | 2 | `jump_scrollbar_from_pointer` | A press on the empty scrollbar track goes to the clicked position, animated through the |
| 17627–17656 | 30 | — | &mut self | 4 | 2 | `arm_scrollbar_drag` | Record that the pointer now owns the thumb, and tell the surface it is being dragged. |
| 17658–17732 | 75 | — | &mut self | 7 | 3 | `apply_scrollbar_progress` | Move the surface `kind` scrolls to `target_progress` (0.0 is the top, 1.0 the bottom). |
| 17734–17791 | 58 | — | &mut self | 3 | 6 | `animate_editor_scroll_to_progress` | 1 await · Travel the editor to `target_progress` through the editor's own scroll tween. |
| 17793–17822 | 30 | — | &mut self | 2 | 1 | `update_scrollbar_drag` | — |
| 17824–17835 | 12 | — | &mut self | 4 | 1 | `end_scrollbar_drag` | — |
| 17837–17909 | 73 | — | &self | 4 | 4 | `render_scrollbar` | — |
| 17910–17937 | 28 | — | &mut self | 1 | 1 | `on_quick_open` | — |
| 17938–17961 | 24 | — | &mut self | 1 | 1 | `activate_global_search` | — |
| 17963–17965 | 3 | — | &mut self | 0 | 0 | `on_search_all` | — |
| 17966–18006 | 41 | — | &mut self | 3 | 4 | `spawn_external_export_target` | — |
| 18008–18011 | 4 | — | &mut self | 0 | 0 | `spawn_external_export` | — |
| 18013–18065 | 53 | — | &mut self | 6 | 8 | `on_save_note` | 1 await |
| 18067–18074 | 8 | — | &mut self | 1 | 2 | `on_undo` | — |
| 18075–18082 | 8 | — | &mut self | 1 | 2 | `on_redo` | — |
| 18084–18092 | 9 | — | &self | 0 | 0 | `formatting_targets_editor` | — |
| 18094–18117 | 24 | — | &self | 1 | 2 | `markdown_formatting_document` | The document a Markdown formatting command may edit, if there is one. |
| 18119–18141 | 23 | — | &mut self | 2 | 3 | `apply_markdown_wrap` | — |
| 18143–18168 | 26 | — | &mut self | 2 | 3 | `apply_markdown_separator` | `Cmd+Alt+H`: insert a thematic break as its own paragraph, with a blank line above and |
| 18170–18192 | 23 | — | &mut self | 2 | 3 | `apply_markdown_heading` | — |
| 18194–18221 | 28 | — | &mut self | 2 | 3 | `apply_markdown_code_block` | `Cmd+§`: fence the selection, or the current line when nothing is selected. |
| 18223–18225 | 3 | — | &mut self | 0 | 0 | `on_toggle_bold` | — |
| 18227–18229 | 3 | — | &mut self | 0 | 0 | `on_toggle_italic` | — |
| 18231–18238 | 8 | — | &mut self | 0 | 0 | `on_toggle_strikethrough` | — |
| 18240–18247 | 8 | — | &mut self | 0 | 0 | `on_toggle_inline_code` | — |
| 18249–18256 | 8 | — | &mut self | 0 | 0 | `on_toggle_code_block` | — |
| 18258–18260 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_1` | — |
| 18262–18264 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_2` | — |
| 18266–18268 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_3` | — |
| 18270–18272 | 3 | — | &mut self | 0 | 0 | `on_insert_separator` | — |
| 18273–18290 | 18 | — | &mut self | 1 | 1 | `copy_editor_selection` | — |
| 18292–18320 | 29 | — | &mut self | 2 | 1 | `cut_editor_selection` | — |
| 18322–18331 | 10 | — | &self | 1 | 1 | `vault_switcher_selected_text` | — |
| 18333–18339 | 7 | — | &self | 0 | 1 | `copy_vault_switcher_selection` | — |
| 18341–18351 | 11 | — | &mut self | 0 | 1 | `cut_vault_switcher_selection` | — |
| 18353–18361 | 9 | — | &mut self | 1 | 1 | `paste_vault_switcher_clipboard` | — |
| 18363–18369 | 7 | — | &mut self | 0 | 0 | `select_all_vault_switcher` | — |
| 18371–18379 | 9 | — | &self | 1 | 1 | `search_input_selected_text` | — |
| 18381–18387 | 7 | — | &self | 0 | 1 | `copy_search_input_selection` | — |
| 18389–18395 | 7 | — | &mut self | 0 | 1 | `cut_search_input_selection` | — |
| 18397–18403 | 7 | — | &mut self | 0 | 1 | `paste_search_input_clipboard` | — |
| 18405–18411 | 7 | — | &mut self | 0 | 0 | `select_all_search_input` | — |
| 18413–18423 | 11 | — | &mut self | 0 | 0 | `paste_editor_clipboard` | Standard paste: insert the clipboard's rich flavour as Markdown where the platform can read |
| 18425–18428 | 4 | — | &mut self | 0 | 0 | `paste_editor_clipboard_literal` | `Shift+Cmd+V`: the escape hatch that skips conversion entirely. |
| 18430–18464 | 35 | — | &mut self | 3 | 2 | `paste_editor_clipboard_inner` | — |
| 18466–18481 | 16 | — | &mut self | 1 | 1 | `select_all_editor` | — |
| 18483–18500 | 18 | — | &mut self | 6 | 6 | `on_copy` | — |
| 18501–18518 | 18 | — | &mut self | 6 | 6 | `on_cut` | — |
| 18519–18536 | 18 | — | &mut self | 6 | 6 | `on_paste` | — |
| 18537–18557 | 21 | — | &mut self | 6 | 6 | `on_paste_plain_text` | `Shift+Cmd+V`. Every input surface pastes literally here: the escape hatch is about the |
| 18558–18577 | 20 | — | &mut self | 6 | 6 | `on_select_all` | — |
| 18578–18628 | 51 | — | &mut self | 7 | 5 | `edit_history` | — |
| 18629–18646 | 18 | — | &mut self | 1 | 1 | `request_close_other_tabs` | Close the tabs "Close Others" would close, keeping `anchor`. |
| 18648–18658 | 11 | — | &mut self | 0 | 1 | `request_close_tabs_to_the_right` | Close the tabs "Close to the Right" would close, starting after `anchor`. |
| 18660–18698 | 39 | — | &mut self | 5 | 3 | `request_close_tabs` | Run a bulk close through [`Self::request_close_tab`] once per candidate. |
| 18700–18716 | 17 | — | &mut self | 2 | 2 | `toggle_tab_lock` | Flip one tab's lock and persist the strip. |
| 18718–18738 | 21 | — | &mut self | 3 | 1 | `set_tab_color` | Set or clear one tab's colour label and persist the strip. |
| 18740–18758 | 19 | — | &mut self | 2 | 2 | `move_tab_by` | Move one tab one slot left (`delta < 0`) or right. |
| 18760–18809 | 50 | — | &mut self | 7 | 5 | `request_close_tab` | — |
| 18811–18832 | 22 | — | &mut self | 2 | 4 | `close_pending_tabs_for_document` | — |
| 18834–18839 | 6 | — | &mut self | 0 | 1 | `on_close_tab` | — |
| 18841–18843 | 3 | — | &mut self | 0 | 0 | `on_next_tab` | — |
| 18845–18847 | 3 | — | &mut self | 0 | 0 | `on_previous_tab` | — |
| 18849–18863 | 15 | — | &mut self | 1 | 1 | `cycle_tab` | Focus the neighbouring tab in the strip. |
| 18865–18869 | 5 | — | &mut self | 0 | 0 | `on_new_note` | — |
| 18870–18874 | 5 | — | &mut self | 0 | 0 | `on_new_folder` | — |
| 18875–18879 | 5 | — | &self | 0 | 0 | `spawn_create` | — |
| 18881–18889 | 9 | — | &self | 1 | 1 | `context_create_parent` | — |
| 18891–18968 | 78 | — | &self | 9 | 7 | `spawn_create_with_parent` | — |
| 18970–18998 | 29 | — | &mut self | 5 | 3 | `keep_mine` | — |
| 19000–19002 | 3 | — | &mut self | 0 | 0 | `on_keep_mine` | — |
| 19004–19027 | 24 | — | &mut self | 2 | 3 | `reload_disk` | — |
| 19029–19031 | 3 | — | &mut self | 0 | 0 | `on_reload_disk` | — |
| 19033–19065 | 33 | — | &mut self | 3 | 6 | `save_copy` | 1 await |
| 19067–19069 | 3 | — | &mut self | 0 | 0 | `on_save_copy` | — |
| 19071–19099 | 29 | — | &mut self | 5 | 2 | `close_tab` | — |
| 19101–19109 | 9 | — | &mut self | 1 | 1 | `prune_unreferenced_clean_documents` | — |
| 19111–19132 | 22 | — | &mut self | 0 | 3 | `sync_session_model` | — |
| 19134–19141 | 8 | — | &mut self | 2 | 1 | `schedule_session_write` | — |
| 19143–19151 | 9 | — | &mut self | 0 | 0 | `mark_session_dirty` | — |
| 19153–19212 | 60 | — | &mut self | 10 | 5 | `maybe_persist_session` | — |
| 19214–19223 | 10 | — | &mut self | 2 | 1 | `schedule_decorations_write` | — |
| 19225–19227 | 3 | — | &mut self | 0 | 0 | `mark_decorations_dirty` | — |
| 19229–19287 | 59 | — | &mut self | 10 | 5 | `maybe_persist_decorations` | — |
| 19289–19302 | 14 | — | &mut self | 1 | 1 | `set_tree_label` | — |
| 19304–19337 | 34 | — | &mut self | 2 | 1 | `sync_tree_list_rows` | — |
| 19339–19371 | 33 | — | &mut self | 2 | 1 | `sync_flat_list_rows` | — |
| 19373–19398 | 26 | — | &mut self | 3 | 3 | `expand_tree_ancestors_for_file` | — |
| 19400–19420 | 21 | — | &mut self | 2 | 1 | `request_sidebar_reveal_for_active_file` | — |
| 19422–19449 | 28 | — | &mut self | 1 | 1 | `disable_sidebar_follow_for_manual_scroll` | A wheel or a scrollbar drag over the file list is the reader taking the scroll back. |
| 19451–19466 | 16 | — | &mut self | 1 | 1 | `apply_deferred_session_dirty` | Perform a session capture+persist a scroll handler queued instead of performing. |
| 19468–19516 | 49 | — | &mut self | 2 | 5 | `install_sidebar_scroll_handlers` | Watch the two file lists for a scroll the reader performed. |
| 19518–19539 | 22 | — | &mut self | 3 | 3 | `toggle_sidebar_follow_active` | — |
| 19541–19561 | 21 | — | &mut self | 3 | 3 | `reveal_pending_tree_file` | — |
| 19563–19579 | 17 | — | &mut self | 3 | 3 | `reveal_pending_flat_file` | — |
| 19581–19594 | 14 | — | &self | 1 | 2 | `flat_row_height` | The painted height of one flat-list row in the mode the settings currently select. |
| 19596–19685 | 90 | — | &mut self | 9 | 5 | `request_flat_previews` | 1 await · Keep the two-line flat list's preview cache warm for the rows on and near the screen. |
| 19687–19699 | 13 | — | &mut self | 1 | 2 | `restore_pending_tree_scroll` | — |
| 19701–19713 | 13 | — | &mut self | 1 | 2 | `restore_pending_flat_scroll` | — |
| 19715–19760 | 46 | — | &mut self | 5 | 3 | `capture_sidebar_view_state_model` | — |
| 19762–19774 | 13 | — | &mut self | 2 | 2 | `capture_sidebar_view_state_if_changed` | — |
| 19776–19783 | 8 | — | &self | 0 | 2 | `document_id_for_relative_path` | — |
| 19785–19799 | 15 | — | &self | 2 | 3 | `spawn_external_reconcile` | — |
| 19801–19837 | 37 | — | &mut self | 2 | 3 | `detach_removed_external_document` | — |
| 19839–19878 | 40 | — | &mut self | 4 | 3 | `remove_external_entry_now` | — |
| 19880–19901 | 22 | — | &mut self | 1 | 2 | `request_remove_external_entry` | — |
| 19903–19912 | 10 | — | &mut self | 1 | 2 | `cancel_external_close_prompt` | — |
| 19914–19936 | 23 | — | &mut self | 3 | 2 | `discard_external_close_prompt` | — |
| 19938–19954 | 17 | — | &self | 3 | 2 | `managed_mirror_forced_base` | — |
| 19956–19959 | 4 | — | &mut self | 0 | 0 | `queue_managed_mirror_flush` | — |
| 19961–19971 | 11 | — | &mut self | 1 | 1 | `begin_external_remove_export` | — |
| 19973–20067 | 95 | — | &mut self | 13 | 6 | `confirm_external_close_save` | 1 await |
| 20069–20591 | 523 | — | &mut self | 28 | 11 | `render_tree` | — |
| 20593–21087 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | — |
| 21089–21338 | 250 | — | &mut self | 10 | 8 | `render_git_changes_sidebar` | — |
| 21340–21402 | 63 | — | &self | 6 | 3 | `render_git_sidebar_callout` | — |
| 21404–21413 | 10 | — | &self | 0 | 2 | `ordered_activity_rail_system_keys` | — |
| 21415–21441 | 27 | — | &self | 0 | 2 | `ordered_activity_rail_plugin_commands` | — |
| 21443–21447 | 5 | — | &self | 0 | 2 | `activity_rail_insertion_line_for` | — |
| 21449–21455 | 7 | — | &mut self | 0 | 0 | `begin_activity_rail_drag` | — |
| 21457–21473 | 17 | — | &mut self | 3 | 1 | `update_activity_rail_drag` | — |
| 21475–21501 | 27 | — | &mut self | 3 | 1 | `finish_activity_rail_gesture` | Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on |
| 21503–21529 | 27 | — | &mut self | 6 | 2 | `reorder_activity_rail_item` | — |
| 21531–21545 | 15 | — | &self | 0 | 0 | `render_sidebar_filter` | The sidebar: the panel only. |
| 21547–21734 | 188 | — | &self | 5 | 5 | `render_filter_field` | One filter field, as a row `row_height` tall. |
| 21736–21901 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | — |
| 21903–21995 | 93 | — | &mut self | 2 | 3 | `render_right_pane` | The right pane: header, mode body, mode switcher, and the resize band on its left edge. |
| 21997–22018 | 22 | — | &self | 1 | 1 | `render_right_pane_header` | The strip at the top of the pane. |
| 22020–22034 | 15 | — | &mut self | 2 | 2 | `render_right_pane_body` | Turn the selected mode into the content the pane frames. |
| 22036–22040 | 5 | — | &mut self | 1 | 1 | `right_pane_content` | — |
| 22042–22088 | 47 | — | &mut self | 1 | 3 | `right_pane_outline` | The outline of the active note, or the reason there is none. |
| 22090–22107 | 18 | — | &self | 0 | 0 | `centre_outline_row` | Put outline row `active` in the middle of the pane. |
| 22109–22225 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | — |
| 22227–22270 | 44 | — | &mut self | 2 | 1 | `sync_outline_list_rows` | Splice the outline list to the headings currently in the note. |
| 22272–22309 | 38 | — | &mut self | 1 | 1 | `activate_outline_heading` | Jump the editor to a heading. |
| 22311–22331 | 21 | — | &self | 1 | 1 | `render_right_pane_switcher` | The mode switcher at the bottom of the pane. |
| 22333–22361 | 29 | — | &self | 1 | 3 | `right_pane_mode_button` | — |
| 22363–22402 | 40 | — | &self | 2 | 3 | `status_right_pane_toggle` | The topbar toggle, placed to the right of the editor-fullscreen control. |
| 22404–22432 | 29 | — | &self | 2 | 3 | `sidebar_follow_button` | — |
| 22434–22463 | 30 | — | &self | 1 | 3 | `tree_sort_button` | — |
| 22465–22527 | 63 | — | &self | 3 | 5 | `collapse_tree_button` | The sidebar's expand/collapse-all control. |
| 22529–22551 | 23 | — | &self | 0 | 3 | `sidebar_settings_button` | The settings entry point that used to live in the sidebar footer. |
| 22553–22572 | 20 | — | &self | 0 | 1 | `rail_search_button` | The search mode's rail entry. |
| 22574–22588 | 15 | — | &self | 0 | 1 | `rail_read_aloud_button` | — |
| 22590–22939 | 350 | — | &self | 12 | 3 | `render_read_aloud_sidebar` | — |
| 22941–22962 | 22 | — | &self | 0 | 1 | `rail_open_vault_button` | The file-tree mode's rail entry. |
| 22964–22979 | 16 | — | &self | 0 | 1 | `rail_flat_files_button` | — |
| 22981–22996 | 16 | — | &self | 0 | 1 | `rail_git_changes_button` | — |
| 22998–23049 | 52 | — | &self | 1 | 4 | `rail_plugin_button` | A plugin command's rail entry. |
| 23051–23097 | 47 | — | &self | 3 | 3 | `rail_plugin_overflow_button` | The rail's overflow control: the arrow that opens the popup holding the plugin modes that |
| 23099–23171 | 73 | — | &self | 4 | 2 | `render_activity_rail_plugin_overflow` | The popup behind the rail's overflow arrow. |
| 23173–23201 | 29 | — | &self | 0 | 3 | `new_note_button` | — |
| 23203–23231 | 29 | — | &self | 0 | 3 | `new_folder_button` | — |
| 23233–23292 | 60 | — | &self | 0 | 3 | `top_vault_selector` | The vault selector, at the left end of the top command bar. |
| 23294–23330 | 37 | — | &self | 2 | 3 | `status_sidebar_toggle` | The sidebar toggle, at the left end of the bottom bar. |
| 23332–23417 | 86 | — | &self | 7 | 4 | `render_search_correction_strip` | — |
| 23419–23455 | 37 | — | &self | 3 | 1 | `render_search_stats_strip` | — |
| 23457–23507 | 51 | — | &mut self | 3 | 2 | `prepare_search_result_rows` | Rebuild the prepared sidebar search rows when any of their inputs changed. |
| 23509–23536 | 28 | — | &mut self | 3 | 1 | `reveal_search_results_page_when_visible` | Reveal the next page of content hits when the last loaded row is already on screen. |
| 23538–23553 | 16 | — | &mut self | 2 | 2 | `sync_search_results_list` | Keep the virtual list's item count in step with the prepared rows. |
| 23555–23572 | 18 | — | &mut self | 2 | 1 | `reveal_selected_search_result` | Scroll the selected row into view. |
| 23574–23593 | 20 | — | &mut self | 2 | 1 | `activate_search_result_row` | Open the prepared sidebar search row the user activated. |
| 23595–24031 | 437 | — | &mut self | 11 | 8 | `render_global_search` | — |
| 24033–24191 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | The breadcrumb row. `Stateful` because the row owns the read-only double click: `.id()` is what |
| 24193–24304 | 112 | — | &mut self | 1 | 3 | `render_topbar` | — |
| 24306–24530 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | The tab strip, which belongs to the editor column. |
| 24532–24560 | 29 | — | &self | 1 | 4 | `render_document_more_control` | — |
| 24562–24627 | 66 | — | &self | 4 | 3 | `render_git_navigation_controls` | — |
| 24629–24642 | 14 | — | &self | 0 | 4 | `active_git_file_changed` | — |
| 24644–24648 | 5 | — | &self | 0 | 0 | `editor_focus_mode_active` | — |
| 24650–24675 | 26 | — | &mut self | 1 | 1 | `sync_editor_focus_mode_panels` | Keep the transient panel composition coherent with the editor's fullscreen mode. |
| 24677–24715 | 39 | — | &mut self | 4 | 2 | `toggle_editor_focus_mode` | — |
| 24717–24736 | 20 | — | &self | 0 | 0 | `render_editor_page_controls` | The editor's page navigation: one chevron up, one chevron down. |
| 24738–24786 | 49 | — | &self | 5 | 8 | `page_control` | One half of the page pair. |
| 24788–24811 | 24 | — | &self | 1 | 3 | `render_editor_focus_control` | — |
| 24813–25160 | 348 | — | &mut self | 16 | 9 | `render_git_history_popup` | — |
| 25162–25190 | 29 | — | &self | 2 | 3 | `history_button` | — |
| 25192–25308 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | — |
| 25310–25378 | 69 | — | &mut self | 6 | 6 | `scroll_editor_to_top` | 1 await |
| 25380–25400 | 21 | — | &mut self | 2 | 1 | `finish_scroll_editor_to_top` | — |
| 25402–25431 | 30 | — | &mut self | 1 | 1 | `scroll_editor_to_bottom` | Jump the editor to the very bottom of the document — the `Shift` half of the page-down control. |
| 25433–25601 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | — |
| 25603–25685 | 83 | — | &mut self | 7 | 3 | `render_editor` | — |
| 25687–25701 | 15 | — | &mut self | 1 | 1 | `focus_find_field` | Move input focus to one of the find bar's fields, opening the replace row when the |
| 25703–25709 | 7 | — | &self | 2 | 1 | `find_field_text` | The text of one find field, without moving focus. |
| 25711–25745 | 35 | — | &self | 2 | 2 | `find_input_byte_for_point` | The byte offset in one find field that lies under `point`. |
| 25747–25776 | 30 | — | &mut self | 3 | 5 | `begin_find_field_pointer` | Press inside one find field: focus it, then place the caret, extend the existing selection |
| 25778–25802 | 25 | — | &mut self | 2 | 1 | `update_find_field_drag` | Extend a find-field selection while the left button is held, which is what makes the |
| 25804–25931 | 128 | — | &self | 8 | 2 | `render_find_field` | One of the find bar's two single-line fields. |
| 25933–26404 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | The in-note find bar. |
| 26406–26463 | 58 | — | &mut self | 0 | 1 | `render_conflict_banner` | — |
| 26465–27106 | 642 | — | &self | 23 | 6 | `render_read_aloud_launch_panel` | — |
| 27108–27206 | 99 | — | &self | 2 | 2 | `render_tts_consent_overlay` | — |
| 27208–27297 | 90 | — | &self | 0 | 3 | `render_read_aloud_document_change_prompt` | — |
| 27299–27313 | 15 | — | &self | 1 | 2 | `status_bar_inset` | The bottom inset a floating surface needs so it clears the bottom bar. |
| 27315–27374 | 60 | — | &self | 2 | 4 | `status_read_aloud_button` | The speaker the bottom bar shows while Read Aloud has a live player. |
| 27376–27508 | 133 | — | &mut self | 1 | 4 | `render_status` | The bottom bar: the sidebar toggle and the mode rail on the left, the file readouts and the |
| 27510–27554 | 45 | — | &self | 10 | 2 | `render_activity_rail` | The horizontal mode rail that sits at the left end of the bottom bar. |
| 27556–27609 | 54 | — | &self | 3 | 4 | `rail_button` | One control in the horizontal mode rail. |
| 27611–27684 | 74 | — | &self | 1 | 2 | `render_spotlight_row` | A palette row whose title is a file name, a folder name or a command title. |
| 27686–27781 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | — |
| 27783–27791 | 9 | — | &self | 0 | 0 | `render_spotlight_section_header` | — |
| 27793–28275 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | — |
| 28277–28359 | 83 | — | &self | 3 | 2 | `render_vault_switcher_search_field` | The vault switcher's name filter, rendered as the popup's header row. |
| 28361–28547 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | — |
| 28549–28556 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 28558–28576 | 19 | — | &mut self | 4 | 2 | `adjust_font_size` | — |
| 28578–28593 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 28595–28605 | 11 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 28607–28647 | 41 | — | &self | 0 | 2 | `settings_font_button` | — |
| 28649–28789 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | — |
| 28791–28815 | 25 | — | — | 0 | 1 | `settings_button` | — |
| 28817–28845 | 29 | — | &self | 2 | 2 | `settings_nav_item` | — |
| 28847–28879 | 33 | — | — | 0 | 0 | `settings_row` | — |
| 28881–29612 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | — |
| 29614–29838 | 225 | — | &mut self | 1 | 3 | `render_plugin_command_picker` | — |
| 29840–30120 | 281 | — | &mut self | 3 | 4 | `render_transform_preview` | — |
| 30122–30263 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | — |
| 30265–30332 | 68 | — | &mut self | 4 | 3 | `render_spell_suggestion_menu` | — |
| 30334–31003 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | — |
| 31005–31151 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | — |
| 31153–31300 | 148 | — | &self | 3 | 3 | `render_git_rename_prompt` | — |
| 31302–31321 | 20 | — | &self | 0 | 1 | `render_notice` | — |

<a id="f8-at-31324"></a>

#### `impl Drop for WorkspaceWindow` — lines 31324–31353 · 30 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 31325–31352 | 28 | — | &mut self | 4 | 1 | `drop` | — |

<a id="f8-at-31355"></a>

#### `impl EntityInputHandler for WorkspaceWindow` — lines 31355–31870 · 516 lines · 8 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 31356–31406 | 51 | — | &mut self | 5 | 2 | `text_for_range` | — |
| 31408–31473 | 66 | — | &mut self | 6 | 2 | `selected_text_range` | — |
| 31475–31512 | 38 | — | &self | 5 | 2 | `marked_text_range` | — |
| 31514–31537 | 24 | — | &mut self | 4 | 1 | `unmark_text` | — |
| 31539–31610 | 72 | — | &mut self | 11 | 4 | `replace_text_in_range` | — |
| 31612–31706 | 95 | — | &mut self | 12 | 3 | `replace_and_mark_text_in_range` | — |
| 31708–31804 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | — |
| 31806–31869 | 64 | — | &mut self | 5 | 3 | `character_index_for_point` | — |

<a id="f8-at-31872"></a>

#### `impl Focusable for WorkspaceWindow` — lines 31872–31876 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 31873–31875 | 3 | — | &self | 0 | 0 | `focus_handle` | — |

<a id="f8-at-32037"></a>

#### `impl Render for EditorSurface` — lines 32037–32802 · 766 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 32038–32801 | 764 | — | &mut self | 31 | 7 | `render` | — |

<a id="f8-at-32804"></a>

#### `impl Render for WorkspaceWindow` — lines 32804–33043 · 240 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 32805–33042 | 238 | — | &mut self | 5 | 3 | `render` | — |

<a id="f8-traits"></a>

### Traits

_No trait definitions._

<a id="f8-fns"></a>

### Free functions

114 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 365–382 | 18 | — | 1 | 1 | `split_activity_rail_plugins` | Split the plugin mode entries into the ones the rail shows inline and the ones behind the |
| 384–398 | 15 | — | 0 | 0 | `rail_section_divider` | The vertical rule that separates one run of rail controls from the next. |
| 647–653 | 7 | — | 2 | 1 | `find_field_slot` | Which slot of `find_input_bounds` a find field's hit-test bounds live in. |
| 666–681 | 16 | — | 0 | 2 | `loading_spinner_glyph` | The busy glyph to draw right now. |
| 683–689 | 7 | — | 0 | 0 | `search_result_tooltip_key` | The tooltip key for the search result at `index`. |
| 691–711 | 21 | — | 0 | 2 | `spotlight_title_text` | A palette row's title with the query's own terms picked out. |
| 713–721 | 9 | — | 0 | 0 | `spotlight_highlight_terms` | The terms a palette row should be highlighted against. |
| 723–725 | 3 | — | 0 | 0 | `activity_rail_plugin_key` | — |
| 727–740 | 14 | — | 4 | 2 | `ordered_visible_activity_rail_keys` | — |
| 742–789 | 48 | — | 6 | 2 | `reordered_activity_rail_preference` | — |
| 791–793 | 3 | — | 0 | 0 | `minimap_wheel_scroll_distance` | — |
| 805–815 | 11 | — | 7 | 1 | `tree_label_color` | — |
| 827–853 | 27 | — | 2 | 2 | `tab_ground` | The ground of one tab: the theme's own active or inactive surface, tinted by the tab's colour |
| 855–866 | 12 | — | 7 | 1 | `tab_label_color_name` | The name a notice gives one label colour, so the confirmation says which swatch landed. |
| 868–902 | 35 | — | 2 | 2 | `selection_highlight_halves` | Where a single-line field's selection highlight falls when its text is split at the caret. |
| 904–910 | 7 | — | 0 | 2 | `unix_now_ms` | — |
| 915–924 | 10 | — | 6 | 1 | `next_git_auto_commit_interval` | — |
| 926–935 | 10 | — | 1 | 2 | `effective_external_status` | — |
| 937–950 | 14 | — | 2 | 1 | `external_entry_needs_save_as` | Whether "Save" has to ask for a path before it can write the mirror out. |
| 952–974 | 23 | — | 4 | 1 | `external_status_color` | The colour that marks a mirror's status. |
| 976–982 | 7 | — | 0 | 0 | `external_status_has_dot` | Whether a mirror's status earns a dot, or only the remove control. |
| 984–1051 | 68 | — | 1 | 4 | `external_status_control` | The mirror status control: a status dot that becomes the remove cross under the pointer. |
| 1053–1076 | 24 | — | 2 | 2 | `flat_node_display_name` | The name a flat file row shows and is matched on. |
| 1092–1116 | 25 | — | 2 | 2 | `flat_row_preview` | The single-line text preview a two-line flat row shows for a note body. |
| 1118–1133 | 16 | — | 0 | 0 | `flat_preview_window` | The row indices whose previews the two-line flat list keeps warm. |
| 1135–1175 | 41 | — | 6 | 4 | `rebase_source_ranges_after_edit` | — |
| 1184–1189 | 6 | — | 1 | 1 | `normalize_editor_paste_text` | — |
| 1191–1214 | 24 | — | 1 | 1 | `shaped_single_line_width` | — |
| 1216–1248 | 33 | — | 0 | 2 | `filter_match_highlights` | The match highlight for a filtered row's label. |
| 1250–1295 | 46 | — | 7 | 4 | `trailing_ellipsis_to_width` | UTF-8-safe trailing ellipsis for the GPUI 0.2.2 text-overflow workaround above. The caller |
| 1297–1418 | 122 | — | 5 | 3 | `excerpt_around_ranges_to_width` | A single-line excerpt of `value` that still contains `focus`, clipped to `max_width_px`. |
| 1321–1341 | 21 | — | 0 | 2 | `head_cut` | nested · Head-anchored cut with every range rebased onto the shorter text. |
| 1420–1457 | 38 | — | 3 | 2 | `match_centred_char_window` | Which char range of a value a match-centred excerpt should cover. |
| 1681–1695 | 15 | — | 0 | 1 | `plugin_manifest_color` | — |
| 1836–1846 | 11 | — | 0 | 1 | `wrapped_row_index` | The index of the **visual row** that `byte` starts, from the byte each wrap boundary opens. |
| 1848–1893 | 46 | — | 4 | 3 | `match_row_segments` | Split a byte range into one `(row, start, end)` triple per **visual row** it spans. |
| 2159–2169 | 11 | — | 0 | 1 | `editor_block_layout_for_line` | — |
| 2723–2738 | 16 | — | 0 | 0 | `tree_projection_cache_matches` | — |
| 31878–31906 | 29 | — | 0 | 3 | `editor_block_has_dynamic_decorations` | — |
| 31908–31922 | 15 | — | 0 | 1 | `editor_block_is_shaped_line_eligible` | — |
| 31924–31984 | 61 | — | 6 | 3 | `editor_shaped_text_runs` | — |
| 31986–32003 | 18 | — | 0 | 0 | `shape_editor_static_line` | — |
| 32005–32029 | 25 | — | 0 | 0 | `shape_editor_number` | — |
| 33045–33056 | 12 | — | 1 | 1 | `compact_single_line_preview` | — |
| 33061–33084 | 24 | — | 1 | 3 | `replacement_summary` | — |
| 33086–33093 | 8 | — | 1 | 2 | `character_count` | `1 character` / `3 characters` -- a count a person would read out loud. |
| 33095–33106 | 12 | — | 0 | 2 | `editor_pointer_row_for_point` | — |
| 33108–33125 | 18 | — | 1 | 1 | `spelling_block_height` | The extra height the editor context menu needs for its spelling block. |
| 33127–33142 | 16 | — | 0 | 0 | `editor_offset_for_pointer` | The source offset under `point`, resolved from the rows painted during prepaint. |
| 33144–33165 | 22 | — | 1 | 1 | `source_offset_for_pointer_row` | The source offset under `point` inside one captured row, resolving a rendered table cell first. |
| 33167–33190 | 24 | — | 0 | 4 | `pointer_cell_for_point` | Which cell of a rendered Markdown table row answers for `point`. |
| 33192–33205 | 14 | — | 2 | 3 | `pointer_cell_horizontal_distance` | How far `point` is outside one cell, horizontally. Zero when the point is within the cell's |
| 33207–33228 | 22 | — | 1 | 3 | `editor_pointer_row_for_selection` | Resolve the row a drag-selection should extend to. |
| 33230–33241 | 12 | — | 2 | 3 | `pointer_row_vertical_distance` | — |
| 33243–33273 | 31 | — | 3 | 3 | `source_offset_for_pointer` | — |
| 33275–33284 | 10 | — | 1 | 1 | `clamp_char_boundary` | — |
| 33286–33299 | 14 | — | 2 | 1 | `rename_cursor_for_position` | — |
| 33308–33316 | 9 | — | 2 | 3 | `rename_word_class` | — |
| 33318–33356 | 39 | — | 6 | 2 | `rename_word_range` | — |
| 33358–33372 | 15 | pub(crate) | 1 | 1 | `word_range_utf16` | The UTF-16 range of the word under `caret_utf16` in a one-line field's text. |
| 33374–33392 | 19 | — | 4 | 4 | `apply_rename_pointer_press` | — |
| 33394–33398 | 5 | — | 0 | 1 | `rename_selection_range` | — |
| 33400–33406 | 7 | — | 2 | 2 | `rename_prepare_selection` | — |
| 33408–33416 | 9 | — | 1 | 2 | `rename_finish_selection` | — |
| 33418–33424 | 7 | — | 1 | 3 | `rename_finish_pointer_selection` | — |
| 33426–33434 | 9 | — | 0 | 1 | `delete_rename_selection` | — |
| 33436–33446 | 11 | — | 1 | 2 | `replace_rename_selection` | — |
| 33448–33467 | 20 | — | 3 | 5 | `sanitize_save_suggestion` | — |
| 33469–33476 | 8 | — | 0 | 1 | `previous_char_boundary` | — |
| 33478–33484 | 7 | — | 0 | 1 | `next_char_boundary` | — |
| 33486–33510 | 25 | — | 3 | 3 | `caret_visibility_scroll_delta` | — |
| 33512–33533 | 22 | — | 2 | 2 | `editor_platform_replacement_range` | Resolve GPUI's platform replacement range without letting a collapsed native range discard an |
| 33535–33547 | 13 | — | 0 | 0 | `editor_body_layout_local_byte` | Convert a visible-text byte into the byte space of the shaped body layout. Markdown list/task |
| 33549–33574 | 26 | — | 6 | 2 | `code_block_rounding` | — |
| 33576–33601 | 26 | — | 4 | 2 | `code_block_copy_range` | — |
| 33603–33611 | 9 | — | 1 | 2 | `git_history_date_label` | — |
| 33613–33615 | 3 | — | 0 | 0 | `git_history_day_label` | — |
| 33617–33624 | 8 | — | 1 | 3 | `editor_selection_anchor_offset` | — |
| 33626–33635 | 10 | — | 0 | 2 | `editor_current_selection_range` | — |
| 33637–33660 | 24 | — | 3 | 2 | `editor_source_offset_from_utf16` | — |
| 33662–33669 | 8 | — | 0 | 0 | `editor_source_range_from_utf16` | — |
| 33671–33679 | 9 | — | 0 | 0 | `editor_utf16_range_from_source` | — |
| 33681–33700 | 20 | pub(crate) | 4 | 4 | `utf8_offset_for_utf16_in_str` | — |
| 33702–33711 | 10 | — | 0 | 0 | `ui_text_scale` | The factor by which interface text grows for a given interface font size. |
| 33713–33715 | 3 | — | 0 | 0 | `scaled_ui_text_px` | — |
| 33717–33720 | 4 | — | 0 | 0 | `ui_text_px` | — |
| 33722–33729 | 8 | — | 0 | 0 | `ui_px` | A length in the same unit as `ui_text_px`: `base` at the interface font size's own scale, times the |
| 33731–33760 | 30 | — | 3 | 3 | `editor_drag_autoscroll_step` | Signed pixels per drag-selection autoscroll tick for a pointer at `pointer_y`, or `None` while the |
| 33762–33782 | 21 | — | 0 | 1 | `read_aloud_highlight_for_revision` | Whether the Read Aloud highlight belongs to the document revision currently on screen. |
| 33822–33865 | 44 | — | 4 | 3 | `editor_scrollbar_frame_units` | Resolve one frame of editor scrollbar / minimap geometry. |
| 33867–33885 | 19 | — | 0 | 0 | `wrap_aware_visible_units` | How many **source lines** a viewport of `viewport_visual_rows` rows shows in a document that is |
| 33887–33893 | 7 | — | 1 | 1 | `scrollbar_progress_from_units` | — |
| 33895–33925 | 31 | — | 3 | 2 | `measured_block_line_height` | The mean painted height of the captured lines belonging to `block_index`, in pixels. |
| 33927–33934 | 8 | — | 0 | 0 | `stable_block_span` | How many source lines one visual block spans, never zero. |
| 33936–33957 | 22 | — | 0 | 0 | `stable_block_height` | The pixel height of one block in the editor's **stable** unit space, from the height of one of |
| 33959–33969 | 11 | — | 0 | 0 | `stable_fraction_within_block` | How far into a block a pixel offset reaches, as a fraction of the block's stable height. |
| 33971–34000 | 30 | — | 0 | 0 | `stable_offset_within_block` | The pixel offset inside a block that names `target_units`, in the same stable space. |
| 34002–34009 | 8 | — | 0 | 0 | `center_fixed_row_list_item` | — |
| 34011–34027 | 17 | — | 2 | 1 | `vertical_scrollbar_geometry` | — |
| 34029–34091 | 63 | — | 9 | 5 | `start_watcher_service` | — |
| 34093–34213 | 121 | — | 13 | 6 | `start_initial_index` | — |
| 34215–34238 | 24 | — | 0 | 1 | `index_document` | — |
| 34240–34253 | 14 | — | 1 | 1 | `selected_character_count` | — |
| 34255–34271 | 17 | — | 0 | 0 | `read_aloud_offset_in_chunk` | The source byte a spoken fraction of the chunk names. |
| 34273–34281 | 9 | — | 0 | 0 | `read_aloud_position` | The position inside the chunk being spoken, from the frozen part and the still-running part. |
| 34283–34301 | 19 | — | 2 | 3 | `focus_mode_panel_transition` | Pure form of the editor-fullscreen panel memory, so the transition table is testable without a |
| 34303–34305 | 3 | — | 0 | 0 | `path_is_within` | — |
| 34307–34309 | 3 | — | 0 | 0 | `normalize_rename_stem` | — |
| 34311–34318 | 8 | — | 0 | 0 | `rename_scroll_offset` | — |
| 34320–34334 | 15 | — | 0 | 1 | `rename_lane_width` | The width a rename lane actually painted, or `estimate` while no frame has measured it yet. |
| 34336–34350 | 15 | — | 1 | 2 | `rename_target_relative_path` | — |
| 34352–34364 | 13 | — | 0 | 1 | `watcher_echo_matches_known_rename` | — |
| 34366–34377 | 12 | — | 1 | 2 | `rewritten_relative_path` | — |
| 34379–34383 | 5 | — | 0 | 1 | `is_markdown_path` | — |

<a id="f8-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 1078–1090 | 13 | — | struct | `FlatPreviewEntry` | 2 | — | One file's cached text preview for the two-line flat list. |
| 1462–1467 | 6 | — | enum | `RenameSurface` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1469–1480 | 12 | — | struct | `RenameEdit` | 8 | Clone, Debug | — |
| 1482–1487 | 6 | — | struct | `ExpectedSelfRename` | 3 | Clone, Debug | — |
| 1489–1508 | 20 | — | struct | `PendingRenamePreview` | 4 | Clone, Debug | The name a rename keeps showing while its filesystem operation is in flight. |
| 1510–1521 | 12 | — | struct | `PendingGitRenameDecision` | 9 | Clone, Debug | — |
| 1523–1529 | 7 | — | struct | `GitRenameInFlight` | 4 | Clone, Debug | — |
| 1531–1540 | 10 | — | enum | `ContextMenuTarget` | 5 | Clone, Debug | — |
| 1542–1548 | 7 | — | struct | `ContextMenuState` | 3 | Clone, Debug | — |
| 1550–1565 | 16 | — | struct | `ContextMenuSpelling` | 2 | Clone, Debug | A spelling request raised by the editor's right-click menu rather than by `Alt+Enter`. |
| 1583–1587 | 5 | — | struct | `PendingSpellSuggestion` | 2 | Clone, Debug | — |
| 1589–1598 | 10 | — | struct | `SpellSuggestionMenu` | 7 | Clone, Debug | — |
| 1600–1604 | 5 | — | enum | `NavigationDisposition` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1606–1616 | 11 | — | enum | `SettingsSection` | 8 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1659–1665 | 7 | — | enum | `FontSettingTarget` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1697–1705 | 9 | — | enum | `ScrollbarKind` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1707–1711 | 5 | — | struct | `ScrollbarDrag` | 2 | Clone, Copy, Debug | — |
| 1713–1720 | 8 | — | struct | `MinimapPointerGesture` | 3 | Clone, Copy, Debug | — |
| 1722–1726 | 5 | — | enum | `SidebarFileView` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1728–1733 | 6 | — | enum | `SidebarPanelMode` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1735–1741 | 7 | — | struct | `TreeDragState` | 4 | Clone, Copy, Debug | — |
| 1743–1747 | 5 | — | enum | `ActivityRailSection` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1749–1753 | 5 | — | struct | `ActivityRailItem` | 2 | Clone, Debug, PartialEq, Eq | — |
| 1755–1760 | 6 | — | struct | `ActivityRailDragState` | 3 | Clone, Debug | — |
| 1771–1789 | 19 | — | enum | `FileOperationKind` | 4 | Clone, Debug | — |
| 1811–1815 | 5 | — | struct | `PendingFileOperation` | 2 | Clone, Debug | — |
| 1817–1821 | 5 | — | struct | `PendingVaultSwitch` | 3 | — | — |
| 1823–1827 | 5 | — | struct | `ExternalClosePrompt` | 2 | Clone, Debug | — |
| 1829–1834 | 6 | — | struct | `EditorShapedLineLayout` | 3 | Clone | — |
| 1895–1899 | 5 | — | enum | `EditorTextLayout` | 2 | Clone | — |
| 2140–2151 | 12 | — | struct | `EditorBlockLayout` | 5 | Clone | — |
| 2171–2186 | 16 | — | struct | `EditorPointerRowLayout` | 6 | Clone | — |
| 2188–2195 | 8 | — | struct | `EditorPointerCellLayout` | 3 | Clone | One cell of a rendered Markdown table row, as the pointer needs it: where the cell was pa… |
| 2197–2208 | 12 | — | struct | `EditorDragAutoscroll` | 3 | Clone, Copy, Debug | The edge-autoscroll that keeps a drag-selection growing while the pointer is held at (or… |
| 2210–2222 | 13 | — | struct | `PendingEditorBlockLayout` | 3 | Clone | — |
| 2236–2242 | 7 | — | struct | `PendingTransformPreview` | 2 | Clone, Debug | — |
| 2244–2248 | 5 | — | struct | `PluginCommandChoice` | 2 | Clone, Debug | — |
| 2250–2260 | 11 | — | struct | `PluginCommandPicker` | 4 | Clone, Debug | — |
| 2262–2268 | 7 | — | struct | `EditorFontMetricsCache` | 4 | Clone, Debug | — |
| 2270–2277 | 8 | — | struct | `EditorPreparedBlockKey` | 5 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 2279–2282 | 4 | — | struct | `EditorPreparedBlockCacheEntry` | 2 | — | — |
| 2284–2289 | 6 | — | struct | `EditorPreparedBlockCache` | 3 | Default | — |
| 2291–2295 | 5 | — | struct | `EditorShapedLineKey` | 2 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 2297–2300 | 4 | — | struct | `EditorShapedLineCacheEntry` | 2 | — | — |
| 2302–2307 | 6 | — | struct | `EditorShapedLineCache` | 3 | Default | — |
| 2309–2314 | 6 | — | struct | `EditorNumberShapeKey` | 3 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 2316–2319 | 4 | — | struct | `EditorNumberShapeCacheEntry` | 2 | — | — |
| 2321–2326 | 6 | — | struct | `EditorNumberShapeCache` | 3 | Default | — |
| 2328–2333 | 6 | — | struct | `EditorTableMetrics` | 2 | — | Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* wid… |
| 2335–2339 | 5 | — | struct | `EditorTableMetricsEntry` | 3 | — | — |
| 2341–2351 | 11 | — | struct | `EditorTableMetricsCache` | 1 | Default | Caches [`EditorTableMetrics`] per table and per typography. |
| 2597–2604 | 8 | — | struct | `EditorTypographySignature` | 5 | Clone, Debug, PartialEq, Eq | — |
| 2606–2618 | 13 | — | struct | `EditorSurface` | 11 | — | — |
| 2714–2721 | 8 | — | struct | `TreeProjectionCache` | 6 | — | — |
| 2740–2742 | 3 | — | struct | `ControlTooltip` | 1 | — | — |
| 2760–2764 | 5 | — | enum | `FileTooltipPlacement` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 2766–2774 | 9 | — | struct | `FileTooltipOverlay` | 6 | — | — |
| 2776–2785 | 10 | — | struct | `FileTooltipPreview` | 2 | Clone | The wrapped excerpt a file tooltip can carry, with the matched ranges inside `text`. |
| 2787–2789 | 3 | — | struct | `TtsRenderQueueTooltip` | 1 | — | — |
| 2815–2820 | 6 | — | struct | `QueuedTtsRender` | 3 | Clone, Debug | — |
| 2822–2826 | 5 | — | struct | `PendingTtsConsent` | 2 | Clone | — |
| 2828–2835 | 8 | — | enum | `PendingTtsAction` | 2 | Clone | — |
| 2837–2843 | 7 | — | struct | `PendingReadAloudDocumentChange` | 4 | Clone, Copy, Debug | — |
| 2845–2879 | 35 | — | struct | `EditorScrollRequest` | 5 | Clone, Copy, Debug | A queued editor scroll: which source line to bring into view, and where in the viewport it |
| 2881–2898 | 18 | — | enum | `EditorPageTurn` | 3 | Clone, Copy, Debug, Default, PartialEq, Eq | Where a page turn is in its life. |
| 2900–2911 | 12 | — | struct | `CodeCopyConfirmation` | 3 | Clone, Copy, Debug, PartialEq, Eq | A code block whose copy control is showing its confirmation. |
| 2923–2938 | 16 | — | struct | `ReplaceUndoReveal` | 3 | Clone, Copy, Debug | Where a single find-bar replacement wrote, and the revision it produced. |
| 2940–3332 | 393 | pub | struct | `WorkspaceWindow` | 187 | — | — |
| 3334–3343 | 10 | — | enum | `LinkDestination` | 2 | — | What a link under the caret resolves to, decided while the document is still borrowed. |
| 33301–33306 | 6 | — | enum | `RenameWordClass` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 33784–33796 | 13 | — | struct | `EditorScrollbarFrameUnits` | 4 | Clone, Copy, Debug | One frame of editor scrollbar and minimap-viewport geometry, resolved from a single autho… |
| 33798–33820 | 23 | — | enum | `EditorPositionAuthority` | 2 | Clone, Copy, Debug, PartialEq, Eq | Which source names the viewport's **top** this frame. |

<a id="f8-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `FlatPreviewEntry` struct | field | `modified` | `Option<SystemTime>` | 1086 | — | — |
| `FlatPreviewEntry` struct | field | `preview` | `Option<SharedString>` | 1087 | — | The single-line preview, or `None` when the file could not be read at all. A failure is c… |
| `RenameSurface` enum | variant | `Tree` | — | 1464 | — | — |
| `RenameSurface` enum | variant | `Flat` | — | 1465 | — | — |
| `RenameSurface` enum | variant | `Header` | — | 1466 | — | — |
| `RenameEdit` struct | field | `file_id` | `FileId` | 1471 | — | — |
| `RenameEdit` struct | field | `relative_path` | `inkvault_core::VaultRelativePath` | 1472 | — | — |
| `RenameEdit` struct | field | `original_value` | `String` | 1473 | — | — |
| `RenameEdit` struct | field | `value` | `String` | 1474 | — | — |
| `RenameEdit` struct | field | `cursor` | `usize` | 1475 | — | — |
| `RenameEdit` struct | field | `selection_anchor` | `Option<usize>` | 1476 | — | — |
| `RenameEdit` struct | field | `surface` | `RenameSurface` | 1477 | — | — |
| `RenameEdit` struct | field | `focus_editor_after_commit` | `bool` | 1478 | — | Header-only Tab intent: commit the normalized rename, then place the caret at source star… |
| `ExpectedSelfRename` struct | field | `from` | `VaultRelativePath` | 1484 | — | — |
| `ExpectedSelfRename` struct | field | `to` | `VaultRelativePath` | 1485 | — | — |
| `ExpectedSelfRename` struct | field | `allow_reverse` | `bool` | 1486 | — | — |
| `PendingRenamePreview` struct | field | `file_id` | `FileId` | 1501 | — | — |
| `PendingRenamePreview` struct | field | `to` | `VaultRelativePath` | 1502 | — | The destination path; the preview retires once the tree carries this. |
| `PendingRenamePreview` struct | field | `label` | `String` | 1504 | — | The sidebar label. A file keeps its extension, a folder is the new name verbatim. |
| `PendingRenamePreview` struct | field | `stem` | `String` | 1506 | — | The stem the editor's virtual title draws. |
| `PendingGitRenameDecision` struct | field | `generation` | `u64` | 1512 | — | — |
| `PendingGitRenameDecision` struct | field | `file_id` | `FileId` | 1513 | — | — |
| `PendingGitRenameDecision` struct | field | `surface` | `RenameSurface` | 1514 | — | — |
| `PendingGitRenameDecision` struct | field | `original_value` | `String` | 1515 | — | — |
| `PendingGitRenameDecision` struct | field | `from` | `VaultRelativePath` | 1516 | — | — |
| `PendingGitRenameDecision` struct | field | `to` | `VaultRelativePath` | 1517 | — | — |
| `PendingGitRenameDecision` struct | field | `new_stem` | `String` | 1518 | — | — |
| `PendingGitRenameDecision` struct | field | `checking` | `bool` | 1519 | — | — |
| `PendingGitRenameDecision` struct | field | `focus_editor_after_commit` | `bool` | 1520 | — | — |
| `GitRenameInFlight` struct | field | `generation` | `u64` | 1525 | — | — |
| `GitRenameInFlight` struct | field | `from` | `VaultRelativePath` | 1526 | — | — |
| `GitRenameInFlight` struct | field | `to` | `VaultRelativePath` | 1527 | — | — |
| `GitRenameInFlight` struct | field | `baseline` | `VaultTreeSnapshot` | 1528 | — | — |
| `ContextMenuTarget` enum | variant | `Editor` | — | 1533 | — | — |
| `ContextMenuTarget` enum | variant | `Tree` | `(FileId, SidebarFileView)` | 1534 | — | — |
| `ContextMenuTarget` enum | variant | `SidebarSort` | `(SidebarFileView)` | 1535 | — | — |
| `ContextMenuTarget` enum | variant | `Document` | — | 1536 | — | — |
| `ContextMenuTarget` enum | variant | `Tab` | `(TabId)` | 1537 | — | The tab strip. The id is the tab the gesture started on, which is *not* necessarily the |
| `ContextMenuState` struct | field | `position` | `Point<Pixels>` | 1544 | — | — |
| `ContextMenuState` struct | field | `target` | `ContextMenuTarget` | 1545 | — | — |
| `ContextMenuState` struct | field | `spelling` | `Option<ContextMenuSpelling>` | 1546 | — | Set when the editor menu was opened over a misspelled word. |
| `ContextMenuSpelling` struct | field | `request` | `SpellSuggestionRequest` | 1558 | — | — |
| `ContextMenuSpelling` struct | field | `suggestions` | `Arc<[String]>` | 1559 | — | The corrections known for the word before the menu was built. |
| `PendingSpellSuggestion` struct | field | `request` | `SpellSuggestionRequest` | 1585 | — | — |
| `PendingSpellSuggestion` struct | field | `anchor` | `Point<Pixels>` | 1586 | — | — |
| `SpellSuggestionMenu` struct | field | `document_id` | `DocumentId` | 1591 | — | — |
| `SpellSuggestionMenu` struct | field | `revision` | `Revision` | 1592 | — | — |
| `SpellSuggestionMenu` struct | field | `source_range` | `Range<SourceOffset>` | 1593 | — | — |
| `SpellSuggestionMenu` struct | field | `word` | `String` | 1594 | — | — |
| `SpellSuggestionMenu` struct | field | `suggestions` | `Arc<[String]>` | 1595 | — | — |
| `SpellSuggestionMenu` struct | field | `selected_index` | `usize` | 1596 | — | — |
| `SpellSuggestionMenu` struct | field | `anchor` | `Point<Pixels>` | 1597 | — | — |
| `NavigationDisposition` enum | variant | `CurrentTab` | — | 1602 | — | — |
| `NavigationDisposition` enum | variant | `NewTab` | — | 1603 | — | — |
| `SettingsSection` enum | variant | `General` | — | 1608 | — | — |
| `SettingsSection` enum | variant | `Appearance` | — | 1609 | — | — |
| `SettingsSection` enum | variant | `Interface` | — | 1610 | — | — |
| `SettingsSection` enum | variant | `Editor` | — | 1611 | — | — |
| `SettingsSection` enum | variant | `FilesAndLinks` | — | 1612 | — | — |
| `SettingsSection` enum | variant | `Hotkeys` | — | 1613 | — | — |
| `SettingsSection` enum | variant | `CorePlugins` | — | 1614 | — | — |
| `SettingsSection` enum | variant | `CommunityPlugins` | — | 1615 | — | — |
| `FontSettingTarget` enum | variant | `Interface` | — | 1661 | — | — |
| `FontSettingTarget` enum | variant | `Tree` | — | 1662 | — | — |
| `FontSettingTarget` enum | variant | `Editor` | — | 1663 | — | — |
| `FontSettingTarget` enum | variant | `Code` | — | 1664 | — | — |
| `ScrollbarKind` enum | variant | `Tree` | — | 1699 | — | — |
| `ScrollbarKind` enum | variant | `Editor` | — | 1700 | — | — |
| `ScrollbarKind` enum | variant | `GitHistory` | — | 1701 | — | — |
| `ScrollbarKind` enum | variant | `RightPane` | — | 1702 | — | The right pane's outline list. A separate kind rather than a reuse of `Tree` because the… |
| `ScrollbarDrag` struct | field | `kind` | `ScrollbarKind` | 1709 | — | — |
| `ScrollbarDrag` struct | field | `pointer_delta` | `f32` | 1710 | — | — |
| `MinimapPointerGesture` struct | field | `press_y` | `f32` | 1715 | — | — |
| `MinimapPointerGesture` struct | field | `grab_offset_fraction` | `f32` | 1716 | — | Where in the band the reader took hold, as a panel fraction. The drag keeps that point un… |
| `MinimapPointerGesture` struct | field | `dragging` | `bool` | 1719 | — | — |
| `SidebarFileView` enum | variant | `Tree` | — | 1724 | — | — |
| `SidebarFileView` enum | variant | `Flat` | — | 1725 | — | — |
| `SidebarPanelMode` enum | variant | `Tree` | — | 1730 | — | — |
| `SidebarPanelMode` enum | variant | `FlatFiles` | — | 1731 | — | — |
| `SidebarPanelMode` enum | variant | `GitChanges` | — | 1732 | — | — |
| `TreeDragState` struct | field | `file_id` | `FileId` | 1737 | — | — |
| `TreeDragState` struct | field | `origin` | `Point<Pixels>` | 1738 | — | — |
| `TreeDragState` struct | field | `dragging` | `bool` | 1739 | — | — |
| `TreeDragState` struct | field | `view` | `SidebarFileView` | 1740 | — | — |
| `ActivityRailSection` enum | variant | `System` | — | 1745 | — | — |
| `ActivityRailSection` enum | variant | `Community` | — | 1746 | — | — |
| `ActivityRailItem` struct | field | `section` | `ActivityRailSection` | 1751 | — | — |
| `ActivityRailItem` struct | field | `key` | `String` | 1752 | — | — |
| `ActivityRailDragState` struct | field | `item` | `ActivityRailItem` | 1757 | — | — |
| `ActivityRailDragState` struct | field | `origin` | `Point<Pixels>` | 1758 | — | — |
| `ActivityRailDragState` struct | field | `dragging` | `bool` | 1759 | — | — |
| `FileOperationKind` enum | variant | `Rename` | `{ from: VaultRelativePath, new_stem: String }` | 1773 | — | — |
| `FileOperationKind` enum | variant | `GitRename` | `{ from: VaultRelativePath, to: VaultRelativePath }` | 1777 | — | — |
| `FileOperationKind` enum | variant | `Move` | `{ from: VaultRelativePath, destination: Option<VaultRelativePath> }` | 1781 | — | — |
| `FileOperationKind` enum | variant | `Trash` | `{ from: VaultRelativePath, affected_files: Vec<FileId> }` | 1785 | — | — |
| `PendingFileOperation` struct | field | `kind` | `FileOperationKind` | 1813 | — | — |
| `PendingFileOperation` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1814 | — | — |
| `PendingVaultSwitch` struct | field | `path` | `std::path::PathBuf` | 1818 | — | — |
| `PendingVaultSwitch` struct | field | `window` | `AnyWindowHandle` | 1819 | — | — |
| `PendingVaultSwitch` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1820 | — | — |
| `ExternalClosePrompt` struct | field | `relative_path` | `VaultRelativePath` | 1825 | — | — |
| `ExternalClosePrompt` struct | field | `waiting` | `bool` | 1826 | — | — |
| `EditorShapedLineLayout` struct | field | `line` | `Arc<ShapedLine>` | 1831 | — | — |
| `EditorShapedLineLayout` struct | field | `bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 1832 | — | — |
| `EditorShapedLineLayout` struct | field | `line_height` | `Pixels` | 1833 | — | — |
| `EditorTextLayout` enum | variant | `Rich` | `(TextLayout)` | 1897 | — | — |
| `EditorTextLayout` enum | variant | `Shaped` | `(EditorShapedLineLayout)` | 1898 | — | — |
| `EditorBlockLayout` struct | field | `map` | `Arc<DisplayMap>` | 2142 | — | Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its |
| `EditorBlockLayout` struct | field | `block_index` | `usize` | 2145 | — | — |
| `EditorBlockLayout` struct | field | `line_index` | `usize` | 2146 | — | — |
| `EditorBlockLayout` struct | field | `layout` | `EditorTextLayout` | 2147 | — | — |
| `EditorBlockLayout` struct | field | `visible_offset` | `usize` | 2148 | — | Byte offset in the block's visible text where this shaped layout begins. Hanging-list |
| `EditorPointerRowLayout` struct | field | `bounds` | `Bounds<Pixels>` | 2173 | — | — |
| `EditorPointerRowLayout` struct | field | `block_index` | `usize` | 2174 | — | — |
| `EditorPointerRowLayout` struct | field | `line_index` | `usize` | 2175 | — | — |
| `EditorPointerRowLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 2176 | — | — |
| `EditorPointerRowLayout` struct | field | `visible_offset` | `usize` | 2177 | — | — |
| `EditorPointerRowLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 2178 | — | One entry per cell of a rendered Markdown table row, in column order; empty otherwise. |
| `EditorPointerCellLayout` struct | field | `bounds` | `Bounds<Pixels>` | 2192 | — | — |
| `EditorPointerCellLayout` struct | field | `layout` | `EditorTextLayout` | 2193 | — | — |
| `EditorPointerCellLayout` struct | field | `visible_offset` | `usize` | 2194 | — | — |
| `EditorDragAutoscroll` struct | field | `velocity` | `f32` | 2201 | — | Signed pixels per tick; positive scrolls the document forward (the viewport moves down). |
| `EditorDragAutoscroll` struct | field | `pointer` | `Point<Pixels>` | 2203 | — | The pointer position the selection keeps being extended to. The pointer does not have to… |
| `EditorDragAutoscroll` struct | field | `generation` | `u64` | 2206 | — | Identifies the owning gesture; a newer gesture retires an older task. |
| `PendingEditorBlockLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 2212 | — | The row's own text layout, when the row is one run of text. `None` for a rendered Markdown |
| `PendingEditorBlockLayout` struct | field | `visible_offset` | `usize` | 2215 | — | — |
| `PendingEditorBlockLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 2216 | — | One entry per cell of a rendered Markdown table row; empty for every other row. |
| `PendingTransformPreview` struct | field | `plan` | `TransformPlan` | 2238 | — | — |
| `PendingTransformPreview` struct | field | `rows` | `Arc<[crate::plugins::transform::TransformPreviewRow]>` | 2239 | — | Aligned side-by-side rows. One row is one *change*, so a deleted line carries a `None` af… |
| `PluginCommandChoice` struct | field | `id` | `String` | 2246 | — | — |
| `PluginCommandChoice` struct | field | `title` | `String` | 2247 | — | — |
| `PluginCommandPicker` struct | field | `plugin_id` | `String` | 2252 | — | — |
| `PluginCommandPicker` struct | field | `plugin_name` | `String` | 2253 | — | — |
| `PluginCommandPicker` struct | field | `target_file_name` | `Option<String>` | 2254 | — | Full file name of the document the chosen command will transform. |
| `PluginCommandPicker` struct | field | `commands` | `Vec<PluginCommandChoice>` | 2259 | — | — |
| `EditorFontMetricsCache` struct | field | `family` | `String` | 2264 | — | — |
| `EditorFontMetricsCache` struct | field | `pixel_size` | `f32` | 2265 | — | — |
| `EditorFontMetricsCache` struct | field | `ch_advance` | `f32` | 2266 | — | — |
| `EditorFontMetricsCache` struct | field | `space_advance` | `f32` | 2267 | — | — |
| `EditorPreparedBlockKey` struct | field | `document_id` | `DocumentId` | 2272 | — | — |
| `EditorPreparedBlockKey` struct | field | `revision` | `Revision` | 2273 | — | — |
| `EditorPreparedBlockKey` struct | field | `projection_generation` | `u64` | 2274 | — | — |
| `EditorPreparedBlockKey` struct | field | `block_index` | `usize` | 2275 | — | — |
| `EditorPreparedBlockKey` struct | field | `theme_generation` | `u64` | 2276 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `prepared` | `Arc<editor_block::PreparedBlock>` | 2280 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `stamp` | `u64` | 2281 | — | — |
| `EditorPreparedBlockCache` struct | field | `entries` | `HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>` | 2286 | — | — |
| `EditorPreparedBlockCache` struct | field | `lru` | `VecDeque<(EditorPreparedBlockKey, u64)>` | 2287 | — | — |
| `EditorPreparedBlockCache` struct | field | `clock` | `u64` | 2288 | — | — |
| `EditorShapedLineKey` struct | field | `prepared` | `EditorPreparedBlockKey` | 2293 | — | — |
| `EditorShapedLineKey` struct | field | `typography_generation` | `u64` | 2294 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 2298 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `stamp` | `u64` | 2299 | — | — |
| `EditorShapedLineCache` struct | field | `entries` | `HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>` | 2304 | — | — |
| `EditorShapedLineCache` struct | field | `lru` | `VecDeque<(EditorShapedLineKey, u64)>` | 2305 | — | — |
| `EditorShapedLineCache` struct | field | `clock` | `u64` | 2306 | — | — |
| `EditorNumberShapeKey` struct | field | `value` | `usize` | 2311 | — | — |
| `EditorNumberShapeKey` struct | field | `typography_generation` | `u64` | 2312 | — | — |
| `EditorNumberShapeKey` struct | field | `theme_generation` | `u64` | 2313 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 2317 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `stamp` | `u64` | 2318 | — | — |
| `EditorNumberShapeCache` struct | field | `entries` | `HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>` | 2323 | — | — |
| `EditorNumberShapeCache` struct | field | `lru` | `VecDeque<(EditorNumberShapeKey, u64)>` | 2324 | — | — |
| `EditorNumberShapeCache` struct | field | `clock` | `u64` | 2325 | — | — |
| `EditorTableMetrics` struct | field | `min` | `Vec<f32>` | 2331 | — | — |
| `EditorTableMetrics` struct | field | `max` | `Vec<f32>` | 2332 | — | — |
| `EditorTableMetricsEntry` struct | field | `columns` | `Arc<MarkdownTableColumns>` | 2336 | — | — |
| `EditorTableMetricsEntry` struct | field | `typography_generation` | `u64` | 2337 | — | — |
| `EditorTableMetricsEntry` struct | field | `metrics` | `Arc<EditorTableMetrics>` | 2338 | — | — |
| `EditorTableMetricsCache` struct | field | `entries` | `Vec<EditorTableMetricsEntry>` | 2350 | — | — |
| `EditorTypographySignature` struct | field | `editor_font_family` | `String` | 2599 | — | — |
| `EditorTypographySignature` struct | field | `code_font_family` | `String` | 2600 | — | — |
| `EditorTypographySignature` struct | field | `font_size_bits` | `u32` | 2601 | — | — |
| `EditorTypographySignature` struct | field | `ui_zoom_bits` | `u32` | 2602 | — | — |
| `EditorTypographySignature` struct | field | `reading_mode` | `bool` | 2603 | — | — |
| `EditorSurface` struct | field | `workspace` | `WeakEntity<WorkspaceWindow>` | 2607 | — | — |
| `EditorSurface` struct | field | `font_metrics_cache` | `Option<EditorFontMetricsCache>` | 2608 | — | — |
| `EditorSurface` struct | field | `prepared_blocks` | `Rc<RefCell<EditorPreparedBlockCache>>` | 2609 | — | — |
| `EditorSurface` struct | field | `shaped_lines` | `Rc<RefCell<EditorShapedLineCache>>` | 2610 | — | — |
| `EditorSurface` struct | field | `number_lines` | `Rc<RefCell<EditorNumberShapeCache>>` | 2611 | — | — |
| `EditorSurface` struct | field | `table_metrics` | `Rc<RefCell<EditorTableMetricsCache>>` | 2612 | — | — |
| `EditorSurface` struct | field | `viewport_scene` | `crate::ui::editor_viewport_paint::ViewportScene` | 2613 | — | — |
| `EditorSurface` struct | field | `last_projection` | `Option<Arc<DisplayMap>>` | 2614 | — | — |
| `EditorSurface` struct | field | `projection_generation` | `u64` | 2615 | — | — |
| `EditorSurface` struct | field | `typography_signature` | `Option<EditorTypographySignature>` | 2616 | — | — |
| `EditorSurface` struct | field | `typography_generation` | `u64` | 2617 | — | — |
| `TreeProjectionCache` struct | field | `tree_version` | `u64` | 2715 | — | — |
| `TreeProjectionCache` struct | field | `tree_nodes` | `Arc<[inkvault_core::vault::VaultNode]>` | 2716 | — | — |
| `TreeProjectionCache` struct | field | `sort_mode` | `TreeSortMode` | 2717 | — | — |
| `TreeProjectionCache` struct | field | `expanded_epoch` | `u64` | 2718 | — | — |
| `TreeProjectionCache` struct | field | `manual_epoch` | `u64` | 2719 | — | — |
| `TreeProjectionCache` struct | field | `rows` | `Arc<[VisibleTreeRow]>` | 2720 | — | — |
| `ControlTooltip` struct | field | `text` | `SharedString` | 2741 | — | — |
| `FileTooltipPlacement` enum | variant | `Sidebar` | — | 2762 | — | — |
| `FileTooltipPlacement` enum | variant | `Breadcrumb` | — | 2763 | — | — |
| `FileTooltipOverlay` struct | field | `key` | `String` | 2767 | — | — |
| `FileTooltipOverlay` struct | field | `headline` | `SharedString` | 2768 | — | — |
| `FileTooltipOverlay` struct | field | `details` | `Vec<SharedString>` | 2769 | — | — |
| `FileTooltipOverlay` struct | field | `preview` | `Option<FileTooltipPreview>` | 2770 | — | Optional wrapped, match-highlighted excerpt of the note, shown under the details. |
| `FileTooltipOverlay` struct | field | `anchor` | `Point<Pixels>` | 2772 | — | — |
| `FileTooltipOverlay` struct | field | `placement` | `FileTooltipPlacement` | 2773 | — | — |
| `FileTooltipPreview` struct | field | `text` | `SharedString` | 2783 | — | — |
| `FileTooltipPreview` struct | field | `highlights` | `Vec<Range<usize>>` | 2784 | — | — |
| `TtsRenderQueueTooltip` struct | field | `lines` | `Vec<SharedString>` | 2788 | — | — |
| `QueuedTtsRender` struct | field | `file_name` | `String` | 2817 | — | — |
| `QueuedTtsRender` struct | field | `total` | `usize` | 2818 | — | — |
| `QueuedTtsRender` struct | field | `request` | `RecordingRequest` | 2819 | — | — |
| `PendingTtsConsent` struct | field | `backend` | `PluginTtsBackend` | 2824 | — | — |
| `PendingTtsConsent` struct | field | `action` | `PendingTtsAction` | 2825 | — | — |
| `PendingTtsAction` enum | variant | `Playback` | `(inkvault_core::speech::SpeechPlan)` | 2830 | — | — |
| `PendingTtsAction` enum | variant | `Recording` | `{ plan: inkvault_core::speech::SpeechPlan, file_name: String }` | 2831 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `document_id` | `DocumentId` | 2839 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `observed_revision` | `Revision` | 2840 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_source` | `SourceOffset` | 2841 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_after_keep` | `bool` | 2842 | — | — |
| `EditorScrollRequest` struct | field | `source_line` | `usize` | 2853 | — | — |
| `EditorScrollRequest` struct | field | `centred` | `bool` | 2854 | — | Land the line in the middle of the viewport instead of against its top edge. A find hit r… |
| `EditorScrollRequest` struct | field | `centre_offset` | `Option<usize>` | 2858 | — | The source byte whose **visual row** has to end up centred, for a centred request that is… |
| `EditorScrollRequest` struct | field | `landing` | `Option<ListOffset>` | 2863 | — | Land *exactly* here on the final frame, instead of on the line the interpolation ends at. |
| `EditorScrollRequest` struct | field | `path` | `Option<EditorPagePath>` | 2870 | — | The straight pixel line a page turn travels, when the turn has one to travel. |
| `EditorPageTurn` enum | variant | `Idle` | — | 2891 | — | No page turn in flight. |
| `EditorPageTurn` enum | variant | `Travelling` | — | 2894 | — | The tween is running. |
| `EditorPageTurn` enum | variant | `Landed` | — | 2896 | — | The tween has landed and the history has not been settled against the real position yet. |
| `CodeCopyConfirmation` struct | field | `document_id` | `DocumentId` | 2908 | — | — |
| `CodeCopyConfirmation` struct | field | `block_index` | `usize` | 2909 | — | — |
| `CodeCopyConfirmation` struct | field | `token` | `u64` | 2910 | — | — |
| `ReplaceUndoReveal` struct | field | `document_id` | `DocumentId` | 2935 | — | — |
| `ReplaceUndoReveal` struct | field | `revision` | `Revision` | 2936 | — | — |
| `ReplaceUndoReveal` struct | field | `offset` | `SourceOffset` | 2937 | — | — |
| `WorkspaceWindow` struct | field | `app` | `AppModel` | 2941 | — | — |
| `WorkspaceWindow` struct | field | `vault` | `VaultModel` | 2942 | — | — |
| `WorkspaceWindow` struct | field | `vault_metadata` | `VaultMetadata` | 2943 | — | — |
| `WorkspaceWindow` struct | field | `editor` | `EditorViewState` | 2944 | — | — |
| `WorkspaceWindow` struct | field | `search` | `SearchState` | 2945 | — | — |
| `WorkspaceWindow` struct | field | `find` | `FindState` | 2946 | — | — |
| `WorkspaceWindow` struct | field | `find_worker` | `FindWorker` | 2947 | — | — |
| `WorkspaceWindow` struct | field | `events_tx` | `Sender<AppEvent>` | 2948 | — | — |
| `WorkspaceWindow` struct | field | `events_rx` | `Receiver<AppEvent>` | 2949 | — | — |
| `WorkspaceWindow` struct | field | `index_writer` | `IndexWriter` | 2950 | — | — |
| `WorkspaceWindow` struct | field | `search_worker` | `SearchWorker` | 2951 | — | — |
| `WorkspaceWindow` struct | field | `search_highlight_worker` | `SearchHighlightWorker` | 2952 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_worker` | `SpellcheckWorker` | 2953 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_requested` | `Option<(DocumentId, Revision)>` | 2954 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_document` | `Option<DocumentId>` | 2955 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_revision` | `Option<Revision>` | 2956 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_ranges` | `Arc<[Range<SourceOffset>]>` | 2957 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_suggestions` | `HashMap<String, Arc<[String]>>` | 2958 | — | The corrections for the words the last completed spell-check pass flagged, keyed by the w… |
| `WorkspaceWindow` struct | field | `spellcheck_last_error` | `Option<String>` | 2973 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_pending` | `Option<PendingSpellSuggestion>` | 2974 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_menu` | `Option<SpellSuggestionMenu>` | 2975 | — | — |
| `WorkspaceWindow` struct | field | `save_worker` | `SaveWorker` | 2976 | — | — |
| `WorkspaceWindow` struct | field | `git_worker` | `GitWorker` | 2977 | — | — |
| `WorkspaceWindow` struct | field | `git` | `GitUiState` | 2978 | — | — |
| `WorkspaceWindow` struct | field | `minimap_worker` | `MinimapWorker` | 2979 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_worker` | `InlineImageWorker` | 2980 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_cache` | `Rc<RefCell<InlineImageCache>>` | 2981 | — | — |
| `WorkspaceWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 2982 | — | — |
| `WorkspaceWindow` struct | field | `plugin_worker` | `PluginWorker` | 2983 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud` | `ReadAloudState` | 2984 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_worker` | `ReadAloudWorker` | 2985 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recorder` | `ReadAloudRecorder` | 2986 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording` | `RecordingState` | 2987 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording_name` | `Option<String>` | 2988 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_render_queue` | `VecDeque<QueuedTtsRender>` | 2989 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_backend` | `SpeechBackend` | 2990 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_panel_open` | `bool` | 2991 | — | Central floating Read Aloud launch/control palette opened from the activity rail. |
| `WorkspaceWindow` struct | field | `read_aloud_panel_was_open` | `bool` | 2993 | — | Remembered Read Aloud palette visibility across an editor-fullscreen period. Focus mode is |
| `WorkspaceWindow` struct | field | `read_aloud_follow_caret` | `Option<SourceOffset>` | 2998 | — | The caret offset Read Aloud follow last placed, while it owns the caret. The pump compares |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_started_at` | `Option<Instant>` | 3001 | — | When the currently audible chunk started, and which chunk it was. Together with the chunk… |
| `WorkspaceWindow` struct | field | `read_aloud_started_index` | `Option<usize>` | 3010 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_elapsed` | `Duration` | 3011 | — | Audible time already accumulated inside the current chunk, i.e. the position the audio wi… |
| `WorkspaceWindow` struct | field | `read_aloud_pause_started_at` | `Option<Instant>` | 3014 | — | `Some` exactly while the session is paused, so the running anchor is known to be stopped. |
| `WorkspaceWindow` struct | field | `read_aloud_offset` | `Option<(DocumentId, Revision, SourceOffset)>` | 3016 | — | Cached estimate of the source offset Read Aloud is speaking right now, with the document… |
| `WorkspaceWindow` struct | field | `read_aloud_settings_open` | `bool` | 3024 | — | Detailed provider/chunk/buffer settings shown in the ordinary left sidebar. |
| `WorkspaceWindow` struct | field | `sidebar_panel_mode` | `SidebarPanelMode` | 3026 | — | — |
| `WorkspaceWindow` struct | field | `pending_tts_consent` | `Option<PendingTtsConsent>` | 3027 | — | — |
| `WorkspaceWindow` struct | field | `pending_read_aloud_document_change` | `Option<PendingReadAloudDocumentChange>` | 3028 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_accepted_stale_revision` | `Option<(DocumentId, Revision)>` | 3029 | — | — |
| `WorkspaceWindow` struct | field | `plugin_request_generation` | `u64` | 3030 | — | — |
| `WorkspaceWindow` struct | field | `plugin_in_flight` | `Option<u64>` | 3031 | — | — |
| `WorkspaceWindow` struct | field | `plugin_preview_build_in_flight` | `Option<u64>` | 3032 | — | — |
| `WorkspaceWindow` struct | field | `plugin_fault_counts` | `HashMap<String, u8>` | 3033 | — | — |
| `WorkspaceWindow` struct | field | `plugin_session_blocked` | `HashSet<String>` | 3034 | — | — |
| `WorkspaceWindow` struct | field | `plugin_command_picker` | `Option<PluginCommandPicker>` | 3035 | — | — |
| `WorkspaceWindow` struct | field | `pending_transform_preview` | `Option<PendingTransformPreview>` | 3036 | — | — |
| `WorkspaceWindow` struct | field | `transform_diff_list` | `ListState` | 3037 | — | — |
| `WorkspaceWindow` struct | field | `minimap_generation` | `u64` | 3038 | — | — |
| `WorkspaceWindow` struct | field | `minimap_observed_signature` | `Option<(DocumentId, Revision, usize)>` | 3039 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatched_signature` | `Option<(DocumentId, Revision, usize)>` | 3040 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatch_due` | `Option<Instant>` | 3041 | — | — |
| `WorkspaceWindow` struct | field | `minimap_snapshot` | `Option<Arc<MinimapSnapshot>>` | 3042 | — | — |
| `WorkspaceWindow` struct | field | `minimap_texture_cache` | `Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>` | 3043 | — | — |
| `WorkspaceWindow` struct | field | `minimap_interaction_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 3044 | — | Exact painted hit surface. Minimap gestures must not borrow editor-list bounds because the |
| `WorkspaceWindow` struct | field | `inline_title_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 3047 | — | Exact painted width of the virtual filename row. The inline title reuses the file-tree |
| `WorkspaceWindow` struct | field | `rename_lane_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 3053 | — | Exact painted width of the rename lane in whichever file list is on screen. |
| `WorkspaceWindow` struct | field | `minimap_pointer_gesture` | `Option<MinimapPointerGesture>` | 3062 | — | — |
| `WorkspaceWindow` struct | field | `minimap_scroll_generation` | `u64` | 3063 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog` | `FontCatalogWorker` | 3064 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog_loading` | `bool` | 3065 | — | — |
| `WorkspaceWindow` struct | field | `focus_handle` | `FocusHandle` | 3066 | — | — |
| `WorkspaceWindow` struct | field | `tree_list` | `ListState` | 3067 | — | — |
| `WorkspaceWindow` struct | field | `tree_list_ids` | `Vec<FileId>` | 3068 | — | — |
| `WorkspaceWindow` struct | field | `tree_projection_cache` | `Option<TreeProjectionCache>` | 3069 | — | — |
| `WorkspaceWindow` struct | field | `tree_expanded_epoch` | `u64` | 3070 | — | — |
| `WorkspaceWindow` struct | field | `tree_manual_epoch` | `u64` | 3071 | — | — |
| `WorkspaceWindow` struct | field | `flat_manual_epoch` | `u64` | 3072 | — | — |
| `WorkspaceWindow` struct | field | `flat_list` | `ListState` | 3073 | — | — |
| `WorkspaceWindow` struct | field | `flat_list_ids` | `Vec<FileId>` | 3074 | — | — |
| `WorkspaceWindow` struct | field | `flat_preview_cache` | `Rc<RefCell<HashMap<VaultRelativePath, FlatPreviewEntry>>>` | 3075 | — | Cached one-line text previews for the two-line flat list, keyed by relative path. |
| `WorkspaceWindow` struct | field | `flat_preview_in_flight` | `HashSet<VaultRelativePath>` | 3082 | — | The paths whose preview read is currently in flight. |
| `WorkspaceWindow` struct | field | `search_results_list` | `ListState` | 3089 | — | Virtual list backing the sidebar search results. A 500-hit search must not materialize 500 |
| `WorkspaceWindow` struct | field | `search_results_revealed` | `Option<(u64, usize)>` | 3093 | — | The `(result epoch, search.selected)` pair the results list was last scrolled for. Keying… |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal` | `Option<FileId>` | 3097 | — | — |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal_center` | `bool` | 3098 | — | — |
| `WorkspaceWindow` struct | field | `deferred_session_dirty` | `bool` | 3099 | — | A session capture+persist a sidebar scroll handler asked for but may not perform itself. |
| `WorkspaceWindow` struct | field | `pending_replace_undo_reveal` | `Option<ReplaceUndoReveal>` | 3107 | — | Where a single find-bar replacement wrote; consumed by the next Undo (see [`ReplaceUndoRe… |
| `WorkspaceWindow` struct | field | `pending_tree_scroll_restore` | `Option<VaultRelativePath>` | 3109 | — | — |
| `WorkspaceWindow` struct | field | `pending_flat_scroll_restore` | `Option<VaultRelativePath>` | 3110 | — | — |
| `WorkspaceWindow` struct | field | `last_sidebar_view_state_capture` | `Option<Instant>` | 3111 | — | — |
| `WorkspaceWindow` struct | field | `index_health_in_flight` | `bool` | 3112 | — | — |
| `WorkspaceWindow` struct | field | `index_health_due` | `Option<Instant>` | 3113 | — | — |
| `WorkspaceWindow` struct | field | `tree_drag` | `Option<TreeDragState>` | 3114 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_drag` | `Option<ActivityRailDragState>` | 3115 | — | — |
| `WorkspaceWindow` struct | field | `editor_surface` | `Entity<EditorSurface>` | 3116 | — | — |
| `WorkspaceWindow` struct | field | `editor_list` | `ListState` | 3117 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_document` | `Option<DocumentId>` | 3118 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_revision` | `Option<Revision>` | 3119 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_line` | `usize` | 3120 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_spans` | `Vec<Range<SourceOffset>>` | 3121 | — | — |
| `WorkspaceWindow` struct | field | `editor_page_anchors` | `Vec<ListOffset>` | 3122 | — | The page positions a page turn has visited, oldest first. The last entry is where the rea… |
| `WorkspaceWindow` struct | field | `editor_page_turn` | `EditorPageTurn` | 3133 | — | Where the page turn in flight is in its life, or [`EditorPageTurn::Idle`]. |
| `WorkspaceWindow` struct | field | `editor_page_anchor_geometry` | `Option<(f32, f32, f32)>` | 3139 | — | The geometry the page history was built against: `(viewport width, viewport height, row |
| `WorkspaceWindow` struct | field | `vertical_caret_column` | `Option<usize>` | 3147 | — | — |
| `WorkspaceWindow` struct | field | `vertical_caret_x` | `Option<f32>` | 3148 | — | — |
| `WorkspaceWindow` struct | field | `caret_reveal_generation` | `u64` | 3149 | — | Cancels the narrow far-offscreen Enter viewport animation when manual navigation takes |
| `WorkspaceWindow` struct | field | `editor_block_layouts` | `Rc<RefCell<Vec<EditorBlockLayout>>>` | 3152 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows` | `Rc<RefCell<Vec<EditorPointerRowLayout>>>` | 3153 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows_offset` | `Rc<RefCell<Option<ListOffset>>>` | 3154 | — | Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read o… |
| `WorkspaceWindow` struct | field | `spotlight_results_content_height` | `Rc<Cell<f32>>` | 3159 | — | Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous |
| `WorkspaceWindow` struct | field | `ime_document` | `Option<DocumentId>` | 3162 | — | — |
| `WorkspaceWindow` struct | field | `ime_marked_range` | `Option<Range<SourceOffset>>` | 3163 | — | — |
| `WorkspaceWindow` struct | field | `search_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 3164 | — | Geometry/drag authority for whichever one-line search field is currently active. Only one |
| `WorkspaceWindow` struct | field | `search_mouse_selection_anchor_utf16` | `Option<usize>` | 3167 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_filter` | `SidebarFilterState` | 3168 | — | The sidebar's name filter. See [`SidebarFilterState`]. |
| `WorkspaceWindow` struct | field | `outline_filter` | `SidebarFilterState` | 3170 | — | The right pane's heading filter, painted in place of the pane's header strip. |
| `WorkspaceWindow` struct | field | `filter_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 3176 | — | Where each filter's text was painted, for point-to-offset mapping, indexed by |
| `WorkspaceWindow` struct | field | `filter_mouse_selection_anchor_utf16` | `[Option<usize>; 2]` | 3184 | — | The UTF-16 offset a filter's drag-selection is anchored at, while the button is held, |
| `WorkspaceWindow` struct | field | `pending_outline_center` | `bool` | 3187 | — | Set when the outline should centre itself on the heading the caret is in, consumed by |
| `WorkspaceWindow` struct | field | `outline_last_active_row` | `Option<usize>` | 3193 | — | The outline row the pane painted as active on the last frame, so "the active heading chan… |
| `WorkspaceWindow` struct | field | `code_copied` | `Option<CodeCopyConfirmation>` | 3199 | — | The code block whose copy control is showing `COPIED`, if any. |
| `WorkspaceWindow` struct | field | `code_copy_token` | `u64` | 3205 | — | Monotone source of [`CodeCopyConfirmation::token`]. |
| `WorkspaceWindow` struct | field | `find_input_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 3207 | — | Hit-test geometry for the find bar's two one-line fields, indexed by `find_field_slot`. |
| `WorkspaceWindow` struct | field | `find_mouse_selection_anchor` | `Option<usize>` | 3212 | — | The fixed end of a find-field drag-selection, in bytes into the focused field. |
| `WorkspaceWindow` struct | field | `git_history_list` | `ListState` | 3214 | — | — |
| `WorkspaceWindow` struct | field | `git_changes_list` | `ListState` | 3215 | — | — |
| `WorkspaceWindow` struct | field | `caret_visible` | `bool` | 3216 | — | — |
| `WorkspaceWindow` struct | field | `next_caret_toggle` | `Instant` | 3217 | — | — |
| `WorkspaceWindow` struct | field | `rename_edit` | `Option<RenameEdit>` | 3218 | — | — |
| `WorkspaceWindow` struct | field | `expected_self_rename` | `Option<ExpectedSelfRename>` | 3219 | — | — |
| `WorkspaceWindow` struct | field | `pending_rename_preview` | `Option<PendingRenamePreview>` | 3220 | — | — |
| `WorkspaceWindow` struct | field | `pending_git_rename` | `Option<PendingGitRenameDecision>` | 3221 | — | — |
| `WorkspaceWindow` struct | field | `git_rename_in_flight` | `Option<GitRenameInFlight>` | 3222 | — | — |
| `WorkspaceWindow` struct | field | `mouse_selection_anchor` | `Option<SourceOffset>` | 3223 | — | — |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll` | `Option<EditorDragAutoscroll>` | 3224 | — | Active drag-selection edge autoscroll, if the pointer is holding at an editor viewport ed… |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll_generation` | `u64` | 3227 | — | — |
| `WorkspaceWindow` struct | field | `context_menu` | `Option<ContextMenuState>` | 3228 | — | — |
| `WorkspaceWindow` struct | field | `media_session` | `MediaSession` | 3229 | — | The host-owned OS media session, and the transport commands it delivers. |
| `WorkspaceWindow` struct | field | `media_session_events` | `Receiver<MediaSessionEvent>` | 3236 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_generation` | `u64` | 3237 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_key` | `Option<String>` | 3238 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_preview` | `Option<(u64, FileTooltipPreview)>` | 3239 | — | Excerpt for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_overlay` | `Option<FileTooltipOverlay>` | 3246 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_open` | `bool` | 3247 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_query` | `String` | 3248 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_utf16` | `Range<usize>` | 3249 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_reversed` | `bool` | 3250 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_marked_range_utf16` | `Option<Range<usize>>` | 3251 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_focused` | `bool` | 3252 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 3253 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_plugin_overflow_open` | `bool` | 3254 | — | True while the rail's plugin-overflow popup is open. |
| `WorkspaceWindow` struct | field | `settings_open` | `bool` | 3261 | — | — |
| `WorkspaceWindow` struct | field | `settings_section` | `SettingsSection` | 3262 | — | — |
| `WorkspaceWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 3263 | — | — |
| `WorkspaceWindow` struct | field | `available_fonts` | `Vec<String>` | 3264 | — | — |
| `WorkspaceWindow` struct | field | `font_picker_list` | `ListState` | 3265 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_active` | `bool` | 3266 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_hovered` | `bool` | 3267 | — | True while the pointer is inside the sidebar resize grab band. Tracked separately from |
| `WorkspaceWindow` struct | field | `right_pane_resize_active` | `bool` | 3271 | — | True while the right pane's resize band owns the pointer gesture. |
| `WorkspaceWindow` struct | field | `right_pane_resize_hovered` | `bool` | 3273 | — | See `sidebar_resize_hovered`: the resize cursor must appear on hover as well as mid-drag,… |
| `WorkspaceWindow` struct | field | `right_pane_resize_origin` | `Option<(f32, f32)>` | 3276 | — | `(pointer_x, width)` in logical pixels, captured when the pane drag started. |
| `WorkspaceWindow` struct | field | `outline_list` | `ListState` | 3282 | — | Virtual list backing the right pane's outline. |
| `WorkspaceWindow` struct | field | `outline_list_offsets` | `Vec<usize>` | 3288 | — | Heading offsets currently spliced into `outline_list`, so a re-render can splice only the |
| `WorkspaceWindow` struct | field | `scrollbar_drag` | `Option<ScrollbarDrag>` | 3291 | — | — |
| `WorkspaceWindow` struct | field | `scroll_to_top_generation` | `u64` | 3292 | — | — |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_generation` | `u64` | 3293 | — | Supersedes an in-flight editor scroll tween. |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_request` | `Option<EditorScrollRequest>` | 3299 | — | A source line the next `tick` should animate to, and whether it belongs in the middle of… |
| `WorkspaceWindow` struct | field | `pending_tab_close` | `HashMap<DocumentId, Vec<TabId>>` | 3306 | — | — |
| `WorkspaceWindow` struct | field | `pending_file_operation` | `Option<PendingFileOperation>` | 3307 | — | — |
| `WorkspaceWindow` struct | field | `pending_vault_switch` | `Option<PendingVaultSwitch>` | 3308 | — | — |
| `WorkspaceWindow` struct | field | `external_workspace` | `Option<ExternalWorkspaceSession>` | 3309 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_exports` | `HashSet<DocumentId>` | 3310 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_save_targets` | `HashMap<DocumentId, std::path::PathBuf>` | 3311 | — | — |
| `WorkspaceWindow` struct | field | `external_close_prompt` | `Option<ExternalClosePrompt>` | 3312 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 3313 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_discard_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 3314 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_export` | `Option<VaultRelativePath>` | 3315 | — | — |
| `WorkspaceWindow` struct | field | `external_existence_checked_at` | `Option<Instant>` | 3316 | — | When the mirror statuses were last re-checked for *existence* only. The check is a `stat`… |
| `WorkspaceWindow` struct | field | `session_dirty_since` | `Option<Instant>` | 3320 | — | — |
| `WorkspaceWindow` struct | field | `last_live_view_state_capture` | `Option<Instant>` | 3321 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_session` | `VaultSession` | 3322 | — | — |
| `WorkspaceWindow` struct | field | `session_write_thread` | `Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>` | 3323 | — | — |
| `WorkspaceWindow` struct | field | `decorations_dirty_since` | `Option<Instant>` | 3324 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_decorations` | `VaultDecorations` | 3325 | — | — |
| `WorkspaceWindow` struct | field | `decorations_write_thread` | `Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>` | 3326 | — | — |
| `WorkspaceWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 3327 | — | — |
| `WorkspaceWindow` struct | field | `_window_activation_subscription` | `gpui::Subscription` | 3328 | — | Re-checks the open document against disk whenever this window becomes active. The vault |
| `LinkDestination` enum | variant | `External` | `(String)` | 3339 | — | A destination the operating system's link handler opens. |
| `LinkDestination` enum | variant | `Vault` | `(VaultRelativePath, String)` | 3341 | — | A vault note, resolved against the tree the way a wikilink is. |
| `RenameWordClass` enum | variant | `Word` | — | 33303 | — | — |
| `RenameWordClass` enum | variant | `Space` | — | 33304 | — | — |
| `RenameWordClass` enum | variant | `Punctuation` | — | 33305 | — | — |
| `EditorScrollbarFrameUnits` struct | field | `total_units` | `f32` | 33788 | — | Whole-document source-line units, from the stable source-unit estimate. |
| `EditorScrollbarFrameUnits` struct | field | `visible_units` | `f32` | 33790 | — | Visible source-line units, always from the stable estimate — see `editor_scrollbar_frame_… |
| `EditorScrollbarFrameUnits` struct | field | `top_units` | `f32` | 33792 | — | Source-line position of the viewport top, from the measured rows when a capture exists. |
| `EditorScrollbarFrameUnits` struct | field | `at_real_bottom` | `bool` | 33794 | — | Whether the document end is genuinely on screen in this frame. |
| `EditorPositionAuthority` enum | variant | `Measured` | — | 33805 | — | The measured rows captured by the previous completed prepaint. |
| `EditorPositionAuthority` enum | variant | `Stable` | — | 33811 | — | The stable source-unit estimate, i.e. the position the app itself last named. |

<a id="f8-mods"></a>

### Modules

#### `caption` — lines 304–304 · 1 lines · 0 items

_No items._

#### `editor_page_math` — lines 655–655 · 1 lines · 0 items

_No items._

#### `fmt` — lines 912–912 · 1 lines · 0 items

_No items._

#### `landing` — lines 1459–1459 · 1 lines · 0 items

_No items._

#### `settings` — lines 1678–1678 · 1 lines · 0 items

_No items._

#### `table_layout` — lines 32031–32031 · 1 lines · 0 items

_No items._

#### `editor_render` — lines 32034–32034 · 1 lines · 0 items

_No items._

#### `find_helpers` — lines 33058–33058 · 1 lines · 0 items

_No items._

#### `tests` (test module) — lines 34385–34386 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration33_table_layout_tests` (test module) — lines 34388–34389 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration27_rename_tests` (test module) — lines 34391–34392 · 2 lines · 0 items

cfg(test)

_No items._

<a id="f8-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 153–153 | — | const | `EVENT_PUMP` | `const EVENT_PUMP: Duration` | — |
| 154–154 | — | const | `AUTOSAVE_DELAY` | `const AUTOSAVE_DELAY: Duration` | — |
| 155–155 | — | const | `SEARCH_DELAY` | `const SEARCH_DELAY: Duration` | — |
| 156–156 | — | const | `SPOTLIGHT_CONTENT_DELAY` | `const SPOTLIGHT_CONTENT_DELAY: Duration` | — |
| 157–157 | — | const | `CARET_BLINK` | `const CARET_BLINK: Duration` | — |
| 162–162 | — | const | `CARET_REVEAL_PRECISE_FRAMES` | `const CARET_REVEAL_PRECISE_FRAMES: u8` | — |
| 163–163 | — | const | `CARET_ENTER_SCROLL_FRAMES` | `const CARET_ENTER_SCROLL_FRAMES: u8` | — |
| 164–164 | — | const | `CARET_ENTER_SCROLL_FRAME` | `const CARET_ENTER_SCROLL_FRAME: Duration` | — |
| 165–165 | — | const | `SESSION_WRITE_DELAY` | `const SESSION_WRITE_DELAY: Duration` | — |
| 166–166 | — | const | `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | `const LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 167–167 | — | const | `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | `const SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 168–168 | — | const | `INDEX_HEALTH_RECHECK_DELAY` | `const INDEX_HEALTH_RECHECK_DELAY: Duration` | — |
| 174–174 | — | const | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | `const EXTERNAL_EXISTENCE_POLL_INTERVAL: Duration` | — |
| 179–179 | — | const | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | `const EXTERNAL_EXISTENCE_ACTIVATION_FLOOR: Duration` | — |
| 180–180 | — | const | `SCROLLBAR_INSET` | `const SCROLLBAR_INSET: f32` | — |
| 181–181 | — | const | `SCROLLBAR_WIDTH` | `const SCROLLBAR_WIDTH: f32` | — |
| 182–182 | — | const | `SCROLLBAR_MIN_THUMB` | `const SCROLLBAR_MIN_THUMB: f32` | — |
| 189–189 | — | const | `SIDEBAR_RESIZE_GRAB_WIDTH` | `const SIDEBAR_RESIZE_GRAB_WIDTH: f32` | — |
| 190–190 | — | const | `SIDEBAR_RESIZE_GRAB_OUTSIDE` | `const SIDEBAR_RESIZE_GRAB_OUTSIDE: f32` | — |
| 191–191 | — | const | `SIDEBAR_RESIZE_GRAB_GROUP` | `const SIDEBAR_RESIZE_GRAB_GROUP: &str` | — |
| 193–204 | — | const | `SIDEBAR_FILTER_HEIGHT` | `const SIDEBAR_FILTER_HEIGHT: f32` | The sidebar name filter's row height and field height. |
| 205–205 | — | const | `SIDEBAR_FILTER_INPUT_HEIGHT` | `const SIDEBAR_FILTER_INPUT_HEIGHT: f32` | — |
| 206–212 | — | const | `SIDEBAR_FILTER_CLEAR_SIZE` | `const SIDEBAR_FILTER_CLEAR_SIZE: f32` | The clear control's box, and the room the field keeps for it. |
| 213–213 | — | const | `SIDEBAR_FILTER_CLEAR_INSET` | `const SIDEBAR_FILTER_CLEAR_INSET: f32` | — |
| 214–215 | — | const | `SIDEBAR_FILTER_CLEAR_RESERVE` | `const SIDEBAR_FILTER_CLEAR_RESERVE: f32` | — |
| 217–224 | — | const | `FLAT_ROW_PREVIEW_MAX_CHARS` | `const FLAT_ROW_PREVIEW_MAX_CHARS: usize` | Character ceiling on a two-line flat row's text preview. |
| 226–231 | — | const | `FLAT_PREVIEW_WINDOW_BACK` | `const FLAT_PREVIEW_WINDOW_BACK: usize` | How far above the flat list's scroll top the warm preview window reaches. |
| 233–238 | — | const | `FLAT_PREVIEW_WINDOW_AHEAD` | `const FLAT_PREVIEW_WINDOW_AHEAD: usize` | How far below the flat list's scroll top the warm preview window reaches. |
| 240–245 | — | const | `FLAT_PREVIEW_CACHE_MAX` | `const FLAT_PREVIEW_CACHE_MAX: usize` | Upper bound on the preview cache, in rows. |
| 247–248 | — | const | `FLAT_TWO_LINE_LINE_HEIGHT` | `const FLAT_TWO_LINE_LINE_HEIGHT: f32` | Height of each of a two-line flat row's two text lines. |
| 250–252 | — | const | `FLAT_TWO_LINE_PREVIEW_SCALE` | `const FLAT_TWO_LINE_PREVIEW_SCALE: f32` | The preview line's text is a touch smaller than the name above it, as the sidebar's searc… |
| 254–254 | — | const | `INLINE_TITLE_FONT_SCALE` | `const INLINE_TITLE_FONT_SCALE: f32` | — |
| 255–255 | — | const | `INLINE_TITLE_ROW_HEIGHT` | `const INLINE_TITLE_ROW_HEIGHT: f32` | — |
| 256–258 | — | const | `INLINE_TITLE_BOTTOM_PADDING` | `const INLINE_TITLE_BOTTOM_PADDING: f32` | Vertical padding the inline title reserves under its single text line. Kept as a constant… |
| 259–259 | — | const | `TREE_DRAG_THRESHOLD_PX` | `const TREE_DRAG_THRESHOLD_PX: f32` | — |
| 260–260 | — | const | `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | `const ACTIVITY_RAIL_DRAG_THRESHOLD_PX: f32` | — |
| 261–267 | — | const | `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | `const ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER: [&str; 5]` | — |
| 268–268 | — | const | `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | `const EDITOR_TOOLBAR_HORIZONTAL_PADDING: f32` | — |
| 269–276 | — | const | `TOPBAR_CONTROL_WIDTH` | `const TOPBAR_CONTROL_WIDTH: f32` | The box one control in the top command bar occupies, and the glyph inside it. |
| 277–277 | — | const | `TOPBAR_CONTROL_HEIGHT` | `const TOPBAR_CONTROL_HEIGHT: f32` | — |
| 278–278 | — | const | `TOPBAR_ICON_SIZE` | `const TOPBAR_ICON_SIZE: f32` | — |
| 279–279 | — | const | `EDITOR_TOOLBAR_CONTROL_GAP` | `const EDITOR_TOOLBAR_CONTROL_GAP: f32` | — |
| 280–287 | — | const | `NORMAL_TOPBAR_HEIGHT` | `const NORMAL_TOPBAR_HEIGHT: f32` | The top command bar's height, and therefore the y a popup anchored under it starts at. |
| 288–295 | — | const | `WINDOWS_CAPTION_BUTTON_WIDTH` | `const WINDOWS_CAPTION_BUTTON_WIDTH: f32` | Width of one Windows caption button. |
| 296–302 | — | const | `WINDOWS_FLOATING_CAPTION_HEIGHT` | `const WINDOWS_FLOATING_CAPTION_HEIGHT: f32` | Height given to the caption where a window has no topbar of its own to hang it from. |
| 307–307 | — | const | `TABBAR_HEIGHT` | `const TABBAR_HEIGHT: f32` | — |
| 309–314 | — | const | `STATUS_BAR_HEIGHT` | `const STATUS_BAR_HEIGHT: f32` | Height of the full-width bottom bar that carries the mode rail and the file readouts. |
| 316–321 | — | const | `RAIL_BUTTON_SIZE` | `const RAIL_BUTTON_SIZE: f32` | The mode rail is horizontal, inside the bottom bar: one row of controls reading left to r… |
| 322–322 | — | const | `RAIL_ICON_SIZE` | `const RAIL_ICON_SIZE: f32` | — |
| 323–323 | — | const | `RAIL_ITEM_GAP` | `const RAIL_ITEM_GAP: f32` | — |
| 324–324 | — | const | `RAIL_HORIZONTAL_PADDING` | `const RAIL_HORIZONTAL_PADDING: f32` | — |
| 326–331 | — | const | `RAIL_SECTION_DIVIDER_WIDTH` | `const RAIL_SECTION_DIVIDER_WIDTH: f32` | The rule between the system modes and the plugin commands. |
| 332–332 | — | const | `RAIL_SECTION_DIVIDER_HEIGHT` | `const RAIL_SECTION_DIVIDER_HEIGHT: f32` | — |
| 333–333 | — | const | `RAIL_SECTION_DIVIDER_ALPHA` | `const RAIL_SECTION_DIVIDER_ALPHA: f32` | — |
| 335–348 | — | const | `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | `const MAX_ACTIVITY_RAIL_PLUGIN_MODES: usize` | How many plugin-contributed mode entries the rail will carry, and how many of them sit in… |
| 349–349 | — | const | `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | `const ACTIVITY_RAIL_INLINE_PLUGIN_MODES: usize` | — |
| 351–356 | — | const | `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | `const ACTIVITY_RAIL_OVERFLOW_COLUMNS: usize` | How many overflow entries share a row in the rail's overflow popup. |
| 358–363 | — | type alias | `ActivityRailPluginEntry` | `type ActivityRailPluginEntry = (String, String, String)` | One plugin-contributed rail entry: `(persisted key, plugin id, command id)`. |
| 400–405 | — | const | `TOP_CHROME_COLLAPSED_WIDTH` | `const TOP_CHROME_COLLAPSED_WIDTH: f32` | Width of the topbar's left chrome while the sidebar is collapsed. |
| 407–413 | — | const | `SEARCH_MIN_INDEXED_QUERY_CHARS` | `const SEARCH_MIN_INDEXED_QUERY_CHARS: usize` | The shortest query the indexed search is asked to answer. |
| 414–414 | — | const | `GIT_HISTORY_POPUP_GAP` | `const GIT_HISTORY_POPUP_GAP: f32` | — |
| 415–415 | — | const | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | `const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32` | — |
| 420–420 | — | const | `EDITOR_DRAG_AUTOSCROLL_BAND` | `const EDITOR_DRAG_AUTOSCROLL_BAND: f32` | — |
| 421–421 | — | const | `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | `const EDITOR_DRAG_AUTOSCROLL_MAX_STEP: f32` | — |
| 422–422 | — | const | `EDITOR_DRAG_AUTOSCROLL_TICK` | `const EDITOR_DRAG_AUTOSCROLL_TICK: Duration` | — |
| 426–426 | — | const | `EDITOR_LIST_OVERDRAW_PX` | `const EDITOR_LIST_OVERDRAW_PX: f32` | — |
| 430–430 | — | const | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | `const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize` | — |
| 431–431 | — | const | `EDITOR_SHAPED_LINE_CACHE_LIMIT` | `const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize` | — |
| 432–432 | — | const | `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | `const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize` | — |
| 433–435 | — | const | `EDITOR_TABLE_METRICS_CACHE_LIMIT` | `const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize` | How many tables keep their measured column widths between frames. Entries are tiny and a… |
| 436–437 | — | const | `TABLE_CELL_PADDING_X` | `const TABLE_CELL_PADDING_X: f32` | Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom. |
| 438–439 | — | const | `TABLE_CELL_RULE_WIDTH` | `const TABLE_CELL_RULE_WIDTH: f32` | Width of the vertical rule drawn between two rendered table cells, in logical pixels. |
| 440–441 | — | const | `TABLE_ROW_EDGE_WIDTH` | `const TABLE_ROW_EDGE_WIDTH: f32` | Width of the border a table row draws along its own left and right edge, in logical pixel… |
| 442–442 | — | const | `TRANSFORM_PREVIEW_OVERDRAW_PX` | `const TRANSFORM_PREVIEW_OVERDRAW_PX: f32` | — |
| 443–443 | — | const | `GIT_STATUS_DELAY` | `const GIT_STATUS_DELAY: Duration` | — |
| 444–444 | — | const | `GIT_CHANGES_REFRESH_INTERVAL` | `const GIT_CHANGES_REFRESH_INTERVAL: Duration` | — |
| 445–445 | — | const | `GIT_HISTORY_LIMIT` | `const GIT_HISTORY_LIMIT: usize` | — |
| 446–446 | — | const | `MINIMAP_UPDATE_DELAY` | `const MINIMAP_UPDATE_DELAY: Duration` | — |
| 447–447 | — | const | `MINIMAP_RETRY_DELAY` | `const MINIMAP_RETRY_DELAY: Duration` | — |
| 448–448 | — | const | `MINIMAP_AUTO_LINE_THRESHOLD` | `const MINIMAP_AUTO_LINE_THRESHOLD: u32` | — |
| 449–449 | — | const | `MINIMAP_WHEEL_LINE_PX` | `const MINIMAP_WHEEL_LINE_PX: f32` | — |
| 450–450 | — | const | `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | `const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32` | — |
| 451–451 | — | const | `MINIMAP_DRAG_THRESHOLD_PX` | `const MINIMAP_DRAG_THRESHOLD_PX: f32` | — |
| 452–452 | — | const | `SCROLL_TO_TOP_FRAMES` | `const SCROLL_TO_TOP_FRAMES: u8` | — |
| 453–453 | — | const | `SCROLL_TO_TOP_FRAME` | `const SCROLL_TO_TOP_FRAME: Duration` | — |
| 454–463 | — | const | `EDITOR_SCROLL_TWEEN_FRAMES` | `const EDITOR_SCROLL_TWEEN_FRAMES: u8` | An in-document scroll tween. Nine frames of 14 ms is about 126 ms: long enough that the e… |
| 464–464 | — | const | `EDITOR_SCROLL_TWEEN_FRAME` | `const EDITOR_SCROLL_TWEEN_FRAME: Duration` | — |
| 465–479 | — | const | `PAGE_SCROLL_OVERLAP_LINES` | `const PAGE_SCROLL_OVERLAP_LINES: f32` | How much of the previous screen a page turn leaves behind, in **lines of body text**. |
| 480–482 | — | const | `PAGE_SCROLL_HISTORY_LIMIT` | `const PAGE_SCROLL_HISTORY_LIMIT: usize` | How many page positions the history keeps. A reader walks forward and back over a handful… |
| 483–483 | — | const | `BASE_REM_SIZE` | `const BASE_REM_SIZE: f32` | — |
| 484–484 | — | const | `UI_ZOOM_STEP` | `const UI_ZOOM_STEP: f32` | — |
| 485–486 | — | const | `EDITOR_FONT_SIZE_STEP` | `const EDITOR_FONT_SIZE_STEP: f32` | One press of `Cmd+=` / `Cmd+-` while the note text owns the keyboard. |
| 487–489 | — | const | `EDITOR_FONT_SIZE_MIN` | `const EDITOR_FONT_SIZE_MIN: f32` | Bounds shared with the Settings window's editor-font control so the shortcut and the cont… |
| 490–490 | — | const | `EDITOR_FONT_SIZE_MAX` | `const EDITOR_FONT_SIZE_MAX: f32` | — |
| 491–493 | — | const | `FIND_FIELD_FONT_BASE` | `const FIND_FIELD_FONT_BASE: f32` | Base point size of the find bar's one-line fields. Shared by the renderer and the pointer… |
| 495–501 | — | const | `FIND_BAR_STANDARD_WIDTH` | `const FIND_BAR_STANDARD_WIDTH: f32` | The find bar's width when it is not spanning the editor. |
| 502–506 | — | const | `FIND_BAR_MIN_WIDTH` | `const FIND_BAR_MIN_WIDTH: f32` | The narrowest the bar may become. In full width it spans the editor, and on a narrow wind… |
| 507–508 | — | const | `FIND_BAR_EDGE_INSET` | `const FIND_BAR_EDGE_INSET: f32` | How far the full-width bar is inset from the editor's left edge. |
| 509–516 | — | const | `FIND_BAR_WIDEN_STRIP_WIDTH` | `const FIND_BAR_WIDEN_STRIP_WIDTH: f32` | The narrow vertical strip on the bar's left edge that switches its width. |
| 517–521 | — | const | `FIND_BAR_CONTROL_SIZE` | `const FIND_BAR_CONTROL_SIZE: f32` | Size of a square control in the bar's trailing action cluster. |
| 522–523 | — | const | `FIND_BAR_OPTION_SIZE` | `const FIND_BAR_OPTION_SIZE: f32` | Size of an option toggle (`Aa` / `W` / `.*`). |
| 524–530 | — | const | `FIND_BAR_OPTIONS_WIDTH` | `const FIND_BAR_OPTIONS_WIDTH: f32` | The width of the option column. |
| 531–532 | — | const | `FIND_BAR_GAP` | `const FIND_BAR_GAP: f32` | The bar's gap, used both between and inside its rows. |
| 533–535 | — | const | `FIND_BAR_OPTION_GAP` | `const FIND_BAR_OPTION_GAP: f32` | The tighter gap *inside* the option group, so `Aa W .*` reads as one cluster sitting left… |
| 536–540 | — | const | `FIND_BAR_ACTION_WIDTH` | `const FIND_BAR_ACTION_WIDTH: f32` | The width shared by the two text actions (`Find`, `Replace`). |
| 541–542 | — | const | `FIND_BAR_FIELD_COLUMN` | `const FIND_BAR_FIELD_COLUMN: usize` | Which entry of [`FIND_BAR_COLUMNS`] is the flexible text field. |
| 543–565 | — | const | `FIND_BAR_COLUMNS` | `const FIND_BAR_COLUMNS: [f32; 7]` | The find bar's column template, shared by the query row and the replace row. |
| 567–572 | — | const | `FIND_BAR_ALL_WIDTH` | `const FIND_BAR_ALL_WIDTH: f32` | The width of `All`, which spans the query row's last two columns including the gap betwee… |
| 574–579 | — | const | `_` | `const _: ()` | The template's one flexible column has to be the field's. |
| 581–582 | — | const | `FIND_EVENT_TTL` | `const FIND_EVENT_TTL: Duration` | How long a find-local event message replaces the counter before the counter comes back. |
| 584–589 | — | const | `FIND_EVENT_FADE` | `const FIND_EVENT_FADE: Duration` | How long the cross-fade between the counter and an event message takes. |
| 591–596 | — | const | `FIND_COUNT_ALPHA` | `const FIND_COUNT_ALPHA: f32` | The counter block's text alphas. |
| 597–597 | — | const | `FIND_COUNT_EMPTY_ALPHA` | `const FIND_COUNT_EMPTY_ALPHA: f32` | — |
| 598–598 | — | const | `FIND_EVENT_ALPHA` | `const FIND_EVENT_ALPHA: f32` | — |
| 600–607 | — | const | `FIND_REGEX_METACHARACTERS` | `const FIND_REGEX_METACHARACTERS: &[char]` | The characters a regex reads as syntax rather than as text to search for. |
| 609–614 | — | const | `FIND_END_OF_MATCHES_NOTICE` | `const FIND_END_OF_MATCHES_NOTICE: &str` | Shown when a stepper runs into the end of the match set. |
| 615–615 | — | const | `FIND_START_OF_MATCHES_NOTICE` | `const FIND_START_OF_MATCHES_NOTICE: &str` | — |
| 616–622 | — | const | `FIND_COUNT_PENDING_LABEL` | `const FIND_COUNT_PENDING_LABEL: &str` | The counter's reading while the match set does not belong to the note's current revision. |
| 623–625 | — | const | `FIND_NO_MORE_BELOW` | `const FIND_NO_MORE_BELOW: &str` | The same edge, appended to a replacement that did happen. Lower case, because it is the s… |
| 626–626 | — | const | `FIND_NO_MORE_ABOVE` | `const FIND_NO_MORE_ABOVE: &str` | — |
| 628–632 | — | const | `FIND_MATCH_OUTLINE_WIDTH` | `const FIND_MATCH_OUTLINE_WIDTH: f32` | The stroke around a find-bar match in the editor. |
| 633–638 | — | const | `FIND_MATCH_CORNER_RADIUS` | `const FIND_MATCH_CORNER_RADIUS: f32` | The corner radius of a match outline. |
| 640–645 | — | const | `TOOLTIP_PREVIEW_LINE_CHARS` | `const TOOLTIP_PREVIEW_LINE_CHARS: usize` | Characters of a tooltip preview that are assumed to fit on one wrapped line. |
| 658–664 | — | const | `SPINNER_GLYPH_STEP` | `const SPINNER_GLYPH_STEP: Duration` | How long one glyph of the shared `◐◓◑◒` busy indicator stays on screen. |
| 674–674 | — | const | `GLYPHS` | `const GLYPHS: [&str; 4]` | — |
| 795–803 | — | const | `TREE_LABEL_OPTIONS` | `const TREE_LABEL_OPTIONS: [TreeLabelColor; 7]` | — |
| 817–824 | — | const | `TAB_LABEL_TINT_ALPHA` | `const TAB_LABEL_TINT_ALPHA: f32` | How strongly a tab's colour label tints its ground. |
| 825–825 | — | const | `TAB_LABEL_TINT_ALPHA_ACTIVE` | `const TAB_LABEL_TINT_ALPHA_ACTIVE: f32` | — |
| 1567–1571 | — | const | `CONTEXT_MENU_SPELLING_ROWS` | `const CONTEXT_MENU_SPELLING_ROWS: usize` | How many corrections the editor's right-click menu offers above Cut/Copy/Paste. |
| 1573–1581 | — | const | `CONTEXT_MENU_SPELLING_ROW_IDS` | `const CONTEXT_MENU_SPELLING_ROW_IDS: [&str; CONTEXT_MENU_SPELLING_ROWS]` | Stable element ids for the suggestion rows, indexed by row. |
| 1762–1769 | — | type alias | `SidebarFilterState` | `type SidebarFilterState = FilterField` | The sidebar's name filter and the right pane's heading filter. |
| 2913–2914 | — | const | `CODE_COPY_CONFIRMATION_TTL` | `const CODE_COPY_CONFIRMATION_TTL: Duration` | How long a code block's copy control reads `COPIED` before it goes back to `COPY`. |
| 2916–2921 | — | const | `CODE_COPY_CONTROL_MIN_WIDTH` | `const CODE_COPY_CONTROL_MIN_WIDTH: f32` | The copy control's width, sized for the longer of its two labels. |
| 26635–26635 | — | const | `READ_ALOUD_TIMELINE_BUCKETS` | `const READ_ALOUD_TIMELINE_BUCKETS: usize` | — |

<a id="f8-tests"></a>

### Tests

0 test item(s) over 0 lines (0.0%) in 3 test module(s).

| Test module | Lines | Len | Tests | Items |
| --- | --- | ---: | ---: | ---: |
| `tests` | 34385–34386 | 2 | 0 | 0 |
| `iteration33_table_layout_tests` | 34388–34389 | 2 | 0 | 0 |
| `iteration27_rename_tests` | 34391–34392 | 2 | 0 | 0 |

_None._

<a id="f8-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 32038–32801 | 764 | — | &mut self | 31 | 7 | `render` | `impl Render for EditorSurface` |
| 28881–29612 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 30334–31003 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 26465–27106 | 642 | — | &self | 23 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 20069–20591 | 523 | — | &mut self | 28 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 20593–21087 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 27793–28275 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 25933–26404 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 6161–6615 | 455 | — | &mut self | 58 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 23595–24031 | 437 | — | &mut self | 11 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 3346–3741 | 396 | pub | — | 16 | 7 | `new` | `impl WorkspaceWindow` |
| 14844–15221 | 378 | — | &mut self | 51 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 22590–22939 | 350 | — | &self | 12 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 24813–25160 | 348 | — | &mut self | 16 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 3743–4062 | 320 | — | &mut self | 44 | 4 | `tick` | `impl WorkspaceWindow` |
| 8059–8370 | 312 | — | &mut self | 53 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 29840–30120 | 281 | — | &mut self | 3 | 4 | `render_transform_preview` | `impl WorkspaceWindow` |
| 15606–15884 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 21089–21338 | 250 | — | &mut self | 10 | 8 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 32805–33042 | 238 | — | &mut self | 5 | 3 | `render` | `impl Render for WorkspaceWindow` |
| 7167–7395 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 24306–24530 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 29614–29838 | 225 | — | &mut self | 1 | 3 | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 6915–7126 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 21547–21734 | 188 | — | &self | 5 | 5 | `render_filter_field` | `impl WorkspaceWindow` |
| 28361–28547 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 25433–25601 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 21736–21901 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | `impl WorkspaceWindow` |
| 24033–24191 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 10884–11034 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 31153–31300 | 148 | — | &self | 3 | 3 | `render_git_rename_prompt` | `impl WorkspaceWindow` |
| 31005–31151 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | `impl WorkspaceWindow` |
| 17424–17569 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 30122–30263 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | `impl WorkspaceWindow` |
| 28649–28789 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | `impl WorkspaceWindow` |
| 11467–11605 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 27376–27508 | 133 | — | &mut self | 1 | 4 | `render_status` | `impl WorkspaceWindow` |
| 11336–11465 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 25804–25931 | 128 | — | &self | 8 | 2 | `render_find_field` | `impl WorkspaceWindow` |
| 16796–16922 | 127 | — | &self | 8 | 5 | `render_file_tooltip_overlay` | `impl WorkspaceWindow` |

_Showing 40 of 832 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 20069–20591 | 523 | 11 | 28 | `render_tree` | `impl WorkspaceWindow` |
| 20593–21087 | 495 | 10 | 18 | `render_flat_files` | `impl WorkspaceWindow` |
| 24306–24530 | 225 | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 24813–25160 | 348 | 9 | 16 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 11467–11605 | 139 | 9 | 16 | `apply_search_result` | `impl WorkspaceWindow` |
| 9745–9839 | 95 | 9 | 16 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 30334–31003 | 670 | 8 | 35 | `render_context_menu` | `impl WorkspaceWindow` |
| 23595–24031 | 437 | 8 | 11 | `render_global_search` | `impl WorkspaceWindow` |
| 14844–15221 | 378 | 8 | 51 | `apply_git_result` | `impl WorkspaceWindow` |
| 15606–15884 | 279 | 8 | 31 | `apply_save_result` | `impl WorkspaceWindow` |
| 21089–21338 | 250 | 8 | 10 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 7167–7395 | 229 | 8 | 20 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 6915–7126 | 212 | 8 | 33 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 21736–21901 | 166 | 8 | 9 | `render_sidebar` | `impl WorkspaceWindow` |
| 24033–24191 | 159 | 8 | 10 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 25192–25308 | 117 | 8 | 15 | `sync_editor_list` | `impl WorkspaceWindow` |
| 13804–13882 | 79 | 8 | 8 | `start_pending_editor_scroll_tween` | `impl WorkspaceWindow` |
| 18013–18065 | 53 | 8 | 6 | `on_save_note` | `impl WorkspaceWindow` |
| 24738–24786 | 49 | 8 | 5 | `page_control` | `impl WorkspaceWindow` |
| 32038–32801 | 764 | 7 | 31 | `render` | `impl Render for EditorSurface` |
| 27793–28275 | 483 | 7 | 41 | `render_spotlight` | `impl WorkspaceWindow` |
| 6161–6615 | 455 | 7 | 58 | `apply_event` | `impl WorkspaceWindow` |
| 3346–3741 | 396 | 7 | 16 | `new` | `impl WorkspaceWindow` |
| 8623–8724 | 102 | 7 | 10 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 6820–6913 | 94 | 7 | 13 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 18891–18968 | 78 | 7 | 9 | `spawn_create_with_parent` | `impl WorkspaceWindow` |
| 16007–16081 | 75 | 7 | 4 | `spawn_workspace_switch` | `impl WorkspaceWindow` |
| 8555–8599 | 45 | 7 | 4 | `animate_far_offscreen_enter_to_caret` | `impl WorkspaceWindow` |
| 9028–9064 | 37 | 7 | 6 | `default_rename_stem` | `impl WorkspaceWindow` |
| 26465–27106 | 642 | 6 | 23 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 25433–25601 | 169 | 6 | 16 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 28649–28789 | 141 | 6 | 3 | `render_font_picker` | `impl WorkspaceWindow` |
| 34093–34213 | 121 | 6 | 13 | `start_initial_index` | — |
| 22109–22225 | 117 | 6 | 5 | `render_outline_pane` | `impl WorkspaceWindow` |
| 9318–9431 | 114 | 6 | 14 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 19973–20067 | 95 | 6 | 13 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 25310–25378 | 69 | 6 | 6 | `scroll_editor_to_top` | `impl WorkspaceWindow` |
| 17734–17791 | 58 | 6 | 3 | `animate_editor_scroll_to_progress` | `impl WorkspaceWindow` |
| 9912–9953 | 42 | 6 | 4 | `begin_search_input_pointer` | `impl WorkspaceWindow` |
| 10113–10154 | 42 | 6 | 4 | `begin_filter_pointer` | `impl WorkspaceWindow` |

_Showing 40 of 832 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 6161–6615 | 455 | 58 | 59 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 8059–8370 | 312 | 53 | 54 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 14844–15221 | 378 | 51 | 52 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 3743–4062 | 320 | 44 | 45 | 4 | `tick` | `impl WorkspaceWindow` |
| 27793–28275 | 483 | 41 | 42 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 30334–31003 | 670 | 35 | 36 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 6915–7126 | 212 | 33 | 34 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 32038–32801 | 764 | 31 | 32 | 7 | `render` | `impl Render for EditorSurface` |
| 15606–15884 | 279 | 31 | 32 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 8860–8982 | 123 | 29 | 30 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 20069–20591 | 523 | 28 | 29 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 26465–27106 | 642 | 23 | 24 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 10472–10582 | 111 | 22 | 23 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 7167–7395 | 229 | 20 | 21 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 25933–26404 | 472 | 19 | 20 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 20593–21087 | 495 | 18 | 19 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 4682–4750 | 69 | 18 | 19 | 4 | `read_aloud_buffer_debug_line` | `impl WorkspaceWindow` |
| 28881–29612 | 732 | 17 | 18 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 3346–3741 | 396 | 16 | 17 | 7 | `new` | `impl WorkspaceWindow` |
| 24813–25160 | 348 | 16 | 17 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 25433–25601 | 169 | 16 | 17 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 11467–11605 | 139 | 16 | 17 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 9745–9839 | 95 | 16 | 17 | 9 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 4774–4802 | 29 | 16 | 17 | 2 | `read_aloud_timeline_bucket_color` | `impl WorkspaceWindow` |
| 11336–11465 | 130 | 15 | 16 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 25192–25308 | 117 | 15 | 16 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 17424–17569 | 146 | 14 | 15 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 9318–9431 | 114 | 14 | 15 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 11171–11283 | 113 | 14 | 15 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 9589–9659 | 71 | 14 | 15 | 2 | `handle_global_search_key` | `impl WorkspaceWindow` |
| 12179–12234 | 56 | 14 | 15 | 4 | `handle_find_key` | `impl WorkspaceWindow` |
| 34093–34213 | 121 | 13 | 14 | 6 | `start_initial_index` | — |
| 19973–20067 | 95 | 13 | 14 | 6 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 6820–6913 | 94 | 13 | 14 | 7 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 22590–22939 | 350 | 12 | 13 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 28361–28547 | 187 | 12 | 13 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 10884–11034 | 151 | 12 | 13 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 16367–16467 | 101 | 12 | 13 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 31612–31706 | 95 | 12 | 13 | 3 | `replace_and_mark_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 5317–5394 | 78 | 12 | 13 | 4 | `toggle_read_aloud` | `impl WorkspaceWindow` |

_Showing 40 of 832 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 14844–15221 | 378 | 3 | `apply_git_result` | `impl WorkspaceWindow` |
| 9098–9192 | 95 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 2393–2431 | 39 | 2 | `get_or_insert_with` | `impl EditorPreparedBlockCache` |
| 2465–2500 | 36 | 2 | `get_or_insert_with` | `impl EditorShapedLineCache` |
| 2534–2569 | 36 | 2 | `get_or_insert_with` | `impl EditorNumberShapeCache` |
| 7167–7395 | 229 | 1 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 34093–34213 | 121 | 1 | `start_initial_index` | — |
| 19153–19212 | 60 | 1 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 19229–19287 | 59 | 1 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 34029–34091 | 63 | 1 | `start_watcher_service` | — |
| 9269–9283 | 15 | 1 | `advance_pending_file_operation` | `impl WorkspaceWindow` |
| 15979–15993 | 15 | 1 | `advance_pending_vault_switch` | `impl WorkspaceWindow` |

<a id="f8-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

832 node(s), 1587 resolved edge(s). 6492 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `show_notice` | 4069 | method | 68 | `tick`, `configure_read_aloud_plugin`, `approve_pending_tts_consent`, `toggle_read_aloud`, `start_next_read_aloud_render` |
| `ui_text_px` | 33717 | fn | 48 | `search_input_utf16_for_point`, `filter_utf16_for_point`, `render_git_changes_sidebar`, `render_git_sidebar_callout`, `render_filter_field` |
| `reset_caret_blink` | 4064 | method | 30 | `follow_read_aloud_position`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history` |
| `persist_app_settings` | 16507 | method | 26 | `select_read_aloud_provider`, `cycle_read_aloud_voice`, `cycle_read_aloud_model`, `adjust_read_aloud_speed`, `cycle_read_aloud_style` |
| `editor_is_historical_preview` | 14525 | method | 24 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `begin_editor_selection`, `begin_editor_click_selection`, `extend_editor_selection` |
| `mark_session_dirty` | 19143 | method | 19 | `apply_event`, `apply_reconciled_vault`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow` |
| `search_accepts_platform_input` | 9841 | method | 16 | `update_search_input_drag`, `on_undo`, `on_redo`, `on_copy`, `on_cut` |
| `clamp_char_boundary` | 33275 | fn | 16 | `excerpt_around_ranges_to_width`, `head_cut`, `estimate_read_aloud_offset`, `reload_document_preserving_view`, `restore_active_view_state` |
| `vault_switcher_accepts_platform_input` | 9661 | method | 15 | `on_key_down`, `zoom_shortcut_targets_editor`, `on_copy`, `on_cut`, `on_paste` |
| `utf8_offset_for_utf16_in_str` | 33681 | fn | 15 | `replace_vault_switcher_text`, `handle_vault_switcher_key`, `search_input_adjacent_caret_utf16`, `replace_search_input_text`, `replace_find_text` |
| `active_filter_target` | 10017 | method | 14 | `on_key_down`, `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text` |
| `editor_is_read_only` | 13202 | method | 14 | `plugin_transform_preflight`, `toggle_task_checkbox_at`, `on_key_down`, `editor_accepts_platform_input`, `apply_spell_popup_result` |
| `normalized_search_input_utf16_range` | 9856 | method | 13 | `search_input_caret_utf16`, `begin_search_input_pointer`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `filter_field` | 10002 | method | 12 | `active_filter_target`, `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`, `update_filter_drag` |
| `filter_field_mut` | 10010 | method | 12 | `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `move_filter_caret` |
| `find_accepts_platform_input` | 12487 | method | 12 | `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text`, `on_select_all` |
| `invalidate_search_dispatch` | 10634 | method | 11 | `search_query_mutated`, `close_spotlight`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `stop_read_aloud` | 5658 | method | 10 | `tick`, `cycle_read_aloud_provider`, `cycle_read_aloud_style`, `cycle_read_aloud_request_mode`, `configure_read_aloud_plugin` |
| `sync_reveal_to_active_cursor` | 8464 | method | 10 | `toggle_task_checkbox_at`, `on_key_down`, `platform_edit_applied`, `restore_git_preview`, `apply_markdown_wrap` |
| `persist_vault_metadata` | 16469 | method | 10 | `apply_event`, `ensure_manual_tree_order_seeded`, `ensure_manual_flat_file_order_seeded`, `rewrite_vault_metadata_path_prefix`, `remove_vault_metadata_path_prefix` |
| `refresh_spotlight_fast` | 10884 | method | 9 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `queue_save` | 15555 | method | 9 | `begin_file_operation`, `request_git_commit`, `maybe_autosave`, `apply_save_result`, `request_vault_switch` |
| `editor_focus_mode_active` | 24644 | method | 9 | `navigate_to_file`, `maybe_dispatch_minimap`, `minimap_should_reserve`, `persist_vault_presentation`, `render_topbar` |
| `normalized_vault_switcher_utf16_range` | 9665 | method | 8 | `vault_switcher_caret_utf16`, `replace_vault_switcher_text`, `handle_vault_switcher_key`, `vault_switcher_selected_text`, `text_for_range` |
| `scrollbar_metrics` | 17424 | method | 8 | `minimap_scroll_progress`, `begin_minimap_gesture`, `update_minimap_drag`, `begin_scrollbar_drag`, `jump_scrollbar_from_pointer` |
| `read_aloud_backend_from_settings` | 4150 | method | 7 | `cycle_read_aloud_voice`, `cycle_read_aloud_model`, `toggle_read_aloud`, `toggle_read_aloud_recording`, `reload_plugin_catalog` |
| `disable_read_aloud_follow_for_manual_scroll` | 4335 | method | 7 | `update_editor_drag_autoscroll`, `scroll_editor_from_minimap_wheel`, `page_editor_viewport`, `update_minimap_drag`, `arm_scrollbar_drag` |
| `reset_read_aloud_clock` | 4431 | method | 7 | `close_read_aloud_panel`, `start_read_aloud_plan`, `toggle_read_aloud`, `seek_read_aloud_to`, `stop_read_aloud` |
| `show_read_only_edit_notice` | 13229 | method | 7 | `on_key_down`, `apply_spell_popup_result`, `apply_find_replacement`, `cut_editor_selection`, `paste_editor_clipboard_inner` |
| `rename_selection_range` | 33394 | fn | 7 | `handle_rename_key`, `copy_rename_selection`, `cut_rename_selection`, `render_tree`, `render_flat_files` |
| `unix_now_ms` | 904 | fn | 6 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `refresh_spotlight_fast`, `execute_spotlight_command` |
| `trailing_ellipsis_to_width` | 1250 | fn | 6 | `excerpt_around_ranges_to_width`, `head_cut`, `render_flat_files`, `render_outline_pane`, `render_global_search` |
| `show_find_event` | 4111 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `apply_find_replacement`, `apply_find_result` |
| `navigate_to_file` | 7434 | method | 6 | `reveal_read_aloud_file`, `apply_event`, `spawn_open_note`, `activate_search_selection`, `open_link_at` |
| `capture_active_view_state` | 7578 | method | 6 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `platform_edit_applied` | 8419 | method | 6 | `apply_transform_preview`, `replace_spelling`, `apply_find_replacement`, `paste_editor_clipboard_inner`, `replace_text_in_range` |
| `commit_rename` | 9098 | method | 6 | `on_tree_click`, `open_tree_context_menu`, `handle_rename_key`, `on_quick_open`, `activate_global_search` |
| `release_filter_fields` | 10102 | method | 6 | `begin_search_input_pointer`, `open_find_in_file`, `open_find_replace`, `on_quick_open`, `activate_global_search` |
| `refresh_global_search_fast` | 11036 | method | 6 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `live_find_matches` | 12527 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `navigate_find_match`, `reveal_find_match` |

_Showing 40 of 122 — raise `--max-rows` for the rest._

_11 name(s) reached the caller threshold but are defined more than once (`next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `new`, `new`), so their
in-degree describes the name rather than any one function. They are listed under the
collisions below instead._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

| Name | Lines | Len | Callees | Calls (sample) |
| --- | --- | ---: | ---: | --- |
| `render` | 32805–33042 | 238 | 73 | `editor_focus_mode_active`, `on_close_tab`, `on_copy`, `on_cut`, `on_find_in_file`, `on_insert_separator` |
| `tick` | 3743–4062 | 320 | 43 | `apply_deferred_session_dirty`, `apply_event`, `apply_find_result`, `apply_git_result`, `apply_minimap_result`, `apply_plugin_result` |
| `on_key_down` | 8059–8370 | 312 | 28 | `active_caret_is_far_offscreen`, `active_filter_target`, `animate_far_offscreen_enter_to_caret`, `apply_markdown_wrap`, `cancel_pending_caret_reveal`, `cancel_transform_preview` |
| `apply_event` | 6161–6615 | 455 | 16 | `advance_pending_file_operation`, `apply_pending_search_jump`, `apply_reconciled_vault`, `begin_rename_on`, `close_pending_tabs_for_document`, `expand_tree_ancestors_for_file` |
| `apply_save_result` | 15606–15884 | 279 | 16 | `advance_pending_file_operation`, `advance_pending_git_commit`, `advance_pending_vault_switch`, `cancel_pending_file_operation_for`, `cancel_pending_vault_switch_for`, `close_pending_tabs_for_document` |
| `render_tree` | 20069–20591 | 523 | 16 | `clamp_char_boundary`, `external_entry_statuses`, `external_status_control`, `filter_match_highlights`, `new`, `rename_finish_selection` |
| `render_flat_files` | 20593–21087 | 495 | 16 | `clamp_char_boundary`, `external_entry_statuses`, `external_status_control`, `filter_match_highlights`, `flat_node_display_name`, `new` |
| `render_global_search` | 23595–24031 | 437 | 15 | `excerpt_around_ranges_to_width`, `loading_spinner_glyph`, `new`, `normalized_search_input_utf16_range`, `prepare_search_result_rows`, `render_search_correction_strip` |
| `render` | 32038–32801 | 764 | 15 | `code_block_copy_range`, `code_block_rounding`, `editor_block_has_dynamic_decorations`, `editor_block_is_shaped_line_eligible`, `editor_offset_for_pointer`, `editor_pointer_row_for_point` |
| `navigate_to_file` | 7434–7484 | 51 | 14 | `apply_pending_search_jump`, `capture_active_view_state`, `editor_focus_mode_active`, `ensure_note_loaded`, `mark_session_dirty`, `persist_vault_presentation` |
| `render_sidebar` | 21736–21901 | 166 | 14 | `collapse_tree_button`, `new_folder_button`, `new_note_button`, `render_flat_files`, `render_git_changes_sidebar`, `render_git_sidebar_callout` |
| `render_spotlight` | 27793–28275 | 483 | 13 | `display_path_item_detail`, `loading_spinner_glyph`, `new`, `normalized_search_input_utf16_range`, `render_search_correction_strip`, `render_spotlight_content_row` |
| `replace_and_mark_text_in_range` | 31612–31706 | 95 | 13 | `active_filter_target`, `editor_is_read_only`, `editor_platform_replacement_range`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text` |
| `handle_rename_key` | 8860–8982 | 123 | 12 | `commit_rename`, `copy_rename_selection`, `cut_rename_selection`, `delete_rename_selection`, `next_char_boundary`, `paste_rename_clipboard` |
| `execute_spotlight_command` | 11131–11169 | 39 | 12 | `close_spotlight`, `enter_current_file_spotlight_scope`, `mark_session_dirty`, `on_new_folder`, `on_new_note`, `on_open_settings` |
| `replace_text_in_range` | 31539–31610 | 72 | 12 | `active_filter_target`, `editor_is_read_only`, `editor_platform_replacement_range`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text` |
| `bounds_for_range` | 31708–31804 | 97 | 12 | `active_filter_target`, `editor_block_layout_for_line`, `editor_body_layout_local_byte`, `editor_source_offset_from_utf16`, `filter_field`, `new` |
| `prepare_editor_surface` | 25433–25601 | 169 | 11 | `cancel_pending_caret_reveal`, `centre_editor_list_on_top`, `centred_scroll_row_offset`, `document_language_for_path`, `editor_block_for_offset`, `ensure_active_caret_visible_after_edit` |
| `render_read_aloud_launch_panel` | 26465–27106 | 642 | 11 | `compact_single_line_preview`, `display_name_for_path`, `read_aloud_backend_from_settings`, `read_aloud_buffer_state_color`, `read_aloud_recording_debug_line`, `read_aloud_render_count` |
| `render_activity_rail` | 27510–27554 | 45 | 11 | `ordered_activity_rail_plugin_commands`, `ordered_activity_rail_system_keys`, `rail_flat_files_button`, `rail_git_changes_button`, `rail_open_vault_button`, `rail_plugin_button` |
| `apply_reconciled_vault` | 6617–6689 | 73 | 10 | `handle_external_deltas`, `mark_session_dirty`, `reconcile_manual_created_paths`, `refresh_external_quick_open_items`, `refresh_global_search_fast`, `refresh_spotlight_fast` |
| `navigate_history` | 7538–7576 | 39 | 10 | `capture_active_view_state`, `ensure_note_loaded`, `mark_session_dirty`, `request_sidebar_reveal_for_active_file`, `reset_caret_blink`, `reset_git_view_for_navigation` |
| `handle_spotlight_key` | 10472–10582 | 111 | 10 | `activate_search_selection`, `apply_search_input_history`, `close_spotlight`, `delete_search_input_text`, `enter_current_file_spotlight_scope`, `enter_spotlight_scope` |
| `on_copy` | 18483–18500 | 18 | 10 | `active_filter_target`, `copy_editor_selection`, `copy_filter_selection`, `copy_find_selection`, `copy_rename_selection`, `copy_search_input_selection` |
| `on_cut` | 18501–18518 | 18 | 10 | `active_filter_target`, `cut_editor_selection`, `cut_filter_selection`, `cut_find_selection`, `cut_rename_selection`, `cut_search_input_selection` |
| `on_paste` | 18519–18536 | 18 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_paste_plain_text` | 18537–18557 | 21 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard_literal`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_select_all` | 18558–18577 | 20 | 10 | `active_filter_target`, `find_accepts_platform_input`, `search_accepts_platform_input`, `select_all_editor`, `select_all_filter`, `select_all_find` |
| `text_for_range` | 31356–31406 | 51 | 10 | `active_filter_target`, `editor_source_range_from_utf16`, `editor_utf16_range_from_source`, `filter_field`, `find_accepts_platform_input`, `normalized_search_input_utf16_range` |

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `compact_lru_if_needed` | 3 | ambiguous | impl EditorPreparedBlockCache:2433, impl EditorShapedLineCache:2502, impl EditorNumberShapeCache:2571 |
| `get_or_insert_with` | 3 | ambiguous | impl EditorPreparedBlockCache:2393, impl EditorShapedLineCache:2465, impl EditorNumberShapeCache:2534 |
| `new` | 2 | ambiguous | impl EditorSurface:2621, impl WorkspaceWindow:3346 |
| `next_stamp` | 3 | ambiguous | impl EditorPreparedBlockCache:2388, impl EditorShapedLineCache:2460, impl EditorNumberShapeCache:2529 |
| `prune` | 3 | ambiguous | impl EditorPreparedBlockCache:2441, impl EditorShapedLineCache:2510, impl EditorNumberShapeCache:2579 |
| `render` | 4 | ambiguous | impl Render for ControlTooltip:2745, impl Render for TtsRenderQueueTooltip:2792, impl Render for EditorSurface:32038, impl Render for WorkspaceWindow:32805 |
| `title` | 2 | ambiguous | impl SettingsSection:1619, impl FontSettingTarget:1668 |

**Isolated** — 38 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `tab_label_color_name` | fn | 855–866 | — | — |
| `title` | method | 1619–1630 | — | `impl SettingsSection` |
| `preference` | method | 1632–1643 | — | `impl SettingsSection` |
| `title` | method | 1668–1675 | — | `impl FontSettingTarget` |
| `source` | method | 1792–1799 | — | `impl FileOperationKind` |
| `progress_message` | method | 1801–1808 | — | `impl FileOperationKind` |
| `index_for_position` | method | 2117–2137 | — | `impl EditorTextLayout` |
| `block` | method | 2154–2156 | — | `impl EditorBlockLayout` |
| `get` | method | 2354–2366 | — | `impl EditorTableMetricsCache` |
| `insert` | method | 2368–2384 | — | `impl EditorTableMetricsCache` |
| `confirm_code_copy` | method | 4076–4109 | — | `impl WorkspaceWindow` |
| `minimize_read_aloud_panel` | method | 4608–4614 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 4635–4638 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 4903–4906 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 9470–9483 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 9548–9563 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 9986–9988 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 10180–10182 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 12624–12637 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 12848–12852 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 13550–13571 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 16335–16347 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 16349–16365 | — | `impl WorkspaceWindow` |
| `attach_file_tooltip_preview` | method | 16706–16727 | — | `impl WorkspaceWindow` |
| `end_file_tooltip` | method | 16729–16744 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 16986–16992 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 16994–16997 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 17011–17023 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 17094–17102 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 17110–17124 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 19468–19516 | — | `impl WorkspaceWindow` |
| `cancel_external_close_prompt` | method | 19903–19912 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 21449–21455 | — | `impl WorkspaceWindow` |
| `update_activity_rail_drag` | method | 21457–21473 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 31873–31875 | — | `impl Focusable for WorkspaceWindow` |
| `character_count` | fn | 33086–33093 | — | — |
| `rename_cursor_for_position` | fn | 33286–33299 | — | — |
| `sanitize_save_suggestion` | fn | 33448–33467 | — | — |

</details>

<a id="f8-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 786 | 365–34383 | 31142 | 90.6% | `split_activity_rail_plugins`, `rail_section_divider`, `find_field_slot`, `loading_spinner_glyph` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 786 items**

- `split_activity_rail_plugins` — 365–382
- `rail_section_divider` — 384–398
- `find_field_slot` — 647–653
- `loading_spinner_glyph` — 666–681
- `search_result_tooltip_key` — 683–689
- `spotlight_title_text` — 691–711
- `spotlight_highlight_terms` — 713–721
- `activity_rail_plugin_key` — 723–725
- `ordered_visible_activity_rail_keys` — 727–740
- `reordered_activity_rail_preference` — 742–789
- `minimap_wheel_scroll_distance` — 791–793
- `tree_label_color` — 805–815
- `tab_ground` — 827–853
- `selection_highlight_halves` — 868–902
- `unix_now_ms` — 904–910
- `next_git_auto_commit_interval` — 915–924
- `effective_external_status` — 926–935
- `external_entry_needs_save_as` — 937–950
- `external_status_color` — 952–974
- `external_status_has_dot` — 976–982
- `external_status_control` — 984–1051
- `flat_node_display_name` — 1053–1076
- `flat_row_preview` — 1092–1116
- `flat_preview_window` — 1118–1133
- `rebase_source_ranges_after_edit` — 1135–1175
- `normalize_editor_paste_text` — 1184–1189
- `shaped_single_line_width` — 1191–1214
- `filter_match_highlights` — 1216–1248
- `trailing_ellipsis_to_width` — 1250–1295
- `excerpt_around_ranges_to_width` — 1297–1418
- `head_cut` — 1321–1341
- `match_centred_char_window` — 1420–1457
- `from_preference` — 1645–1656
- `plugin_manifest_color` — 1681–1695
- `wrapped_row_index` — 1836–1846
- `match_row_segments` — 1848–1893
- `len` — 1902–1907
- `line_height` — 1909–1914
- `bounds` — 1916–1923
- `position_for_index` — 1925–1937
- `starts_a_wrapped_row` — 1939–1960
- `caret_position_for_index` — 1962–1977
- `spoken_row_extent` — 1979–2031
- `range_row_rects` — 2033–2115
- `editor_block_layout_for_line` — 2159–2169
- `text` — 2225–2233
- `next_stamp` — 2388–2391
- `get_or_insert_with` — 2393–2431
- `compact_lru_if_needed` — 2433–2439
- `prune` — 2441–2456
- `next_stamp` — 2460–2463
- `get_or_insert_with` — 2465–2500
- `compact_lru_if_needed` — 2502–2508
- `prune` — 2510–2525
- `next_stamp` — 2529–2532
- `get_or_insert_with` — 2534–2569
- `compact_lru_if_needed` — 2571–2577
- `prune` — 2579–2594
- `new` — 2621–2638
- `projection_generation` — 2640–2650
- _… and 726 more_

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 52 | 9390 | 34.4% | 16796–31321 |
| `apply_…` | 25 | 2098 | 7.7% | 5992–28605 |
| `maybe_…` | 12 | 838 | 3.1% | 7167–19287 |
| `on_…` | 49 | 754 | 2.8% | 5751–19069 |
| `editor_…` | 31 | 716 | 2.6% | 7946–24648 |
| `request_…` | 19 | 647 | 2.4% | 6691–19901 |
| `handle_…` | 9 | 646 | 2.4% | 6820–12234 |
| `begin_…` | 20 | 589 | 2.2% | 7837–25776 |
| `new_…` | 3 | 454 | 1.7% | 3346–23231 |
| `toggle_…` | 22 | 401 | 1.5% | 4591–24715 |
| `spawn_…` | 9 | 385 | 1.4% | 4534–19799 |
| `sync_…` | 10 | 374 | 1.4% | 5258–25308 |
| `tick_…` | 2 | 355 | 1.3% | 3743–8032 |
| `read_…` | 15 | 324 | 1.2% | 4150–5725 |
| `reveal_…` | 10 | 307 | 1.1% | 5047–23572 |
| `replace_…` | 8 | 289 | 1.1% | 9696–12622 |
| `refresh_…` | 4 | 267 | 1.0% | 5667–11078 |
| `update_…` | 11 | 259 | 0.9% | 4491–25802 |
| `rail_…` | 8 | 242 | 0.9% | 22553–27609 |
| `scroll_…` | 7 | 236 | 0.9% | 12854–25431 |
| `activate_…` | 5 | 227 | 0.8% | 7505–23593 |
| `set_…` | 13 | 222 | 0.8% | 4310–28593 |
| `prepare_…` | 2 | 220 | 0.8% | 23457–25601 |
| `reindex_…` | 1 | 212 | 0.8% | 6915–7126 |
| `finish_…` | 6 | 211 | 0.8% | 8392–25400 |
| `open_…` | 12 | 209 | 0.8% | 4584–16984 |
| `move_…` | 8 | 196 | 0.7% | 5622–18758 |
| `minimap_…` | 9 | 167 | 0.6% | 13392–14405 |
| `capture_…` | 5 | 163 | 0.6% | 7578–19774 |
| `commit_…` | 4 | 162 | 0.6% | 9098–14792 |
| `scrollbar_…` | 2 | 160 | 0.6% | 14364–17569 |
| `status_…` | 4 | 152 | 0.6% | 22363–27374 |
| `restore_…` | 5 | 149 | 0.5% | 7666–19713 |
| `ensure_…` | 6 | 145 | 0.5% | 4908–16144 |
| `reload_…` | 3 | 142 | 0.5% | 5872–19027 |
| `navigate_…` | 3 | 141 | 0.5% | 7434–12827 |
| `close_…` | 9 | 133 | 0.5% | 4597–19099 |
| `search_…` | 10 | 133 | 0.5% | 9841–18379 |
| `confirm_…` | 2 | 129 | 0.5% | 4076–20067 |
| `settings_…` | 4 | 128 | 0.5% | 28607–28879 |
| `start_…` | 5 | 124 | 0.5% | 4298–13882 |
| `dispatch_…` | 3 | 118 | 0.4% | 5150–15288 |
| `find_…` | 7 | 117 | 0.4% | 12164–25745 |
| `page_…` | 2 | 116 | 0.4% | 13912–24786 |
| `animate_…` | 2 | 103 | 0.4% | 8555–17791 |
| `cycle_…` | 6 | 101 | 0.4% | 4187–18863 |
| `paste_…` | 8 | 101 | 0.4% | 9007–18464 |
| `right_…` | 5 | 96 | 0.4% | 17034–22361 |
| `disable_…` | 3 | 91 | 0.3% | 4335–19449 |
| `active_…` | 5 | 88 | 0.3% | 5862–24642 |
| `place_…` | 2 | 88 | 0.3% | 16217–16305 |
| `queue_…` | 4 | 88 | 0.3% | 5110–19959 |
| `cancel_…` | 8 | 82 | 0.3% | 4903–19912 |
| `cut_…` | 6 | 79 | 0.3% | 8995–18395 |
| `sidebar_…` | 4 | 74 | 0.3% | 10032–22551 |
| `select_…` | 7 | 71 | 0.3% | 4165–18481 |
| `show_…` | 6 | 71 | 0.3% | 4069–16589 |
| `remove_…` | 2 | 70 | 0.3% | 16186–19878 |
| `drain_…` | 2 | 67 | 0.2% | 4505–5256 |
| `collapse_…` | 1 | 63 | 0.2% | 22465–22527 |
| `enter_…` | 3 | 63 | 0.2% | 11080–16578 |
| `focus_…` | 3 | 62 | 0.2% | 9066–25701 |
| `top_…` | 1 | 60 | 0.2% | 23233–23292 |
| `revalidate_…` | 2 | 59 | 0.2% | 6709–6818 |
| `copy_…` | 6 | 57 | 0.2% | 8984–18387 |
| `record_…` | 2 | 56 | 0.2% | 6101–14297 |
| `end_…` | 7 | 55 | 0.2% | 7941–17835 |
| `filter_…` | 5 | 55 | 0.2% | 10002–10083 |
| `advance_…` | 3 | 53 | 0.2% | 9269–15993 |
| `clear_…` | 5 | 51 | 0.2% | 5589–12775 |
| `edit_…` | 1 | 51 | 0.2% | 18578–18628 |
| `arm_…` | 2 | 50 | 0.2% | 9297–17656 |
| `install_…` | 1 | 49 | 0.2% | 19468–19516 |
| `run_…` | 1 | 49 | 0.2% | 5942–5990 |
| `keep_…` | 2 | 47 | 0.2% | 5727–18998 |
| `persist_…` | 3 | 47 | 0.2% | 16469–16517 |
| `plugin_…` | 2 | 47 | 0.2% | 4127–5822 |
| `estimate_…` | 1 | 46 | 0.2% | 4444–4489 |
| `build_…` | 1 | 45 | 0.2% | 5396–5440 |
| `external_…` | 2 | 44 | 0.2% | 10728–10807 |
| `reset_…` | 4 | 44 | 0.2% | 4064–14619 |
| `extend_…` | 2 | 43 | 0.2% | 7917–8057 |
| `jump_…` | 2 | 42 | 0.2% | 4616–17625 |
| `live_…` | 2 | 42 | 0.2% | 12527–14563 |
| `spell_…` | 1 | 41 | 0.2% | 11814–11854 |
| `execute_…` | 1 | 39 | 0.1% | 11131–11169 |
| `rewrite_…` | 1 | 39 | 0.1% | 16146–16184 |
| `expected_…` | 1 | 38 | 0.1% | 7128–7165 |
| `step_…` | 2 | 38 | 0.1% | 13098–13275 |
| `adjust_…` | 3 | 37 | 0.1% | 4248–28576 |
| `default_…` | 1 | 37 | 0.1% | 9028–9064 |
| `detach_…` | 1 | 37 | 0.1% | 19801–19837 |
| `ordered_…` | 2 | 37 | 0.1% | 21404–21441 |
| `vault_…` | 4 | 36 | 0.1% | 5207–18331 |
| `reobserve_…` | 1 | 34 | 0.1% | 10766–10799 |
| `centre_…` | 2 | 33 | 0.1% | 13630–22107 |
| `save_…` | 1 | 33 | 0.1% | 19033–19065 |
| `zoom_…` | 1 | 31 | 0.1% | 13066–13096 |
| `follow_…` | 1 | 30 | 0.1% | 5016–5045 |
| `tree_…` | 1 | 30 | 0.1% | 22434–22463 |
| `history_…` | 1 | 29 | 0.1% | 25162–25190 |
| `approve_…` | 1 | 27 | 0.1% | 4875–4901 |
| `reconcile_…` | 1 | 27 | 0.1% | 16307–16333 |
| `reorder_…` | 1 | 27 | 0.1% | 21503–21529 |
| `centred_…` | 1 | 26 | 0.1% | 13603–13628 |
| `delete_…` | 2 | 26 | 0.1% | 10207–10470 |
| `expand_…` | 1 | 26 | 0.1% | 19373–19398 |
| `platform_…` | 1 | 25 | 0.1% | 8419–8443 |
| `prefetch_…` | 1 | 25 | 0.1% | 5124–5148 |
| `markdown_…` | 1 | 24 | 0.1% | 18094–18117 |
| `schedule_…` | 3 | 24 | 0.1% | 14621–19223 |
| `discard_…` | 1 | 23 | 0.1% | 19914–19936 |
| `resolve_…` | 1 | 23 | 0.1% | 12738–12760 |
| `attach_…` | 1 | 22 | 0.1% | 16706–16727 |
| `configure_…` | 1 | 22 | 0.1% | 4640–4661 |
| `display_…` | 3 | 22 | 0.1% | 10809–10845 |
| `initialize_…` | 1 | 22 | 0.1% | 15223–15244 |
| `current_…` | 2 | 21 | 0.1% | 10584–14578 |
| `seek_…` | 1 | 21 | 0.1% | 5600–5620 |
| `document_…` | 2 | 20 | 0.1% | 10815–19783 |
| `settle_…` | 1 | 18 | 0.1% | 14311–14328 |
| `managed_…` | 1 | 17 | 0.1% | 19938–19954 |
| `rebase_…` | 1 | 17 | 0.1% | 8401–8417 |
| `accept_…` | 1 | 15 | 0.1% | 10661–10675 |
| `stop_…` | 3 | 15 | 0.1% | 5658–8036 |
| `flat_…` | 1 | 14 | 0.1% | 19581–19594 |
| `normalized_…` | 2 | 14 | 0.1% | 9665–9862 |
| `enqueue_…` | 1 | 13 | 0.0% | 5460–5472 |
| `keystroke_…` | 1 | 13 | 0.0% | 13215–13227 |
| `mark_…` | 2 | 12 | 0.0% | 19143–19227 |
| `invalidate_…` | 1 | 11 | 0.0% | 10634–10644 |
| `is_…` | 1 | 10 | 0.0% | 10717–10726 |
| `leave_…` | 1 | 10 | 0.0% | 11120–11129 |
| `release_…` | 1 | 10 | 0.0% | 10102–10111 |
| `context_…` | 1 | 9 | 0.0% | 18881–18889 |
| `formatting_…` | 1 | 9 | 0.0% | 18084–18092 |
| `pause_…` | 1 | 9 | 0.0% | 4421–4429 |
| `prune_…` | 1 | 9 | 0.0% | 19101–19109 |
| `font_…` | 1 | 8 | 0.0% | 28549–28556 |
| `insert_…` | 1 | 8 | 0.0% | 12590–12597 |
| `file_…` | 1 | 7 | 0.0% | 5008–5014 |
| `minimize_…` | 1 | 7 | 0.0% | 4608–4614 |
| `caret_…` | 1 | 6 | 0.0% | 12327–12332 |
| `activity_…` | 1 | 5 | 0.0% | 21443–21447 |

<a id="f8-docs"></a>

### Documentation coverage

339 / 1068 (31.7%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 114 | 49 | 43.0% | 391 |
| method | 718 | 213 | 29.7% | 1466 |
| struct | 55 | 12 | 21.8% | 65 |
| enum | 17 | 3 | 17.6% | 17 |
| type alias | 2 | 2 | 100.0% | 12 |
| impl | 12 | 0 | 0.0% | 0 |
| trait impl | 7 | 0 | 0.0% | 0 |
| const | 132 | 60 | 45.5% | 279 |
| mod | 11 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 2940–3332 | pub | struct | `WorkspaceWindow` | — |
| 3346–3741 | pub | method | `new` | `impl WorkspaceWindow` |
| 33681–33700 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | — |

**Undocumented methods of `impl WorkspaceWindow`** — 461 of 669 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 3346–3741 | 396 | `new` |
| 3743–4062 | 320 | `tick` |
| 4064–4067 | 4 | `reset_caret_blink` |
| 4069–4074 | 6 | `show_notice` |
| 4127–4148 | 22 | `plugin_tts_backend` |
| 4150–4163 | 14 | `read_aloud_backend_from_settings` |
| 4165–4185 | 21 | `select_read_aloud_provider` |
| 4187–4212 | 26 | `cycle_read_aloud_provider` |
| 4214–4229 | 16 | `cycle_read_aloud_voice` |
| 4231–4246 | 16 | `cycle_read_aloud_model` |
| 4248–4253 | 6 | `adjust_read_aloud_speed` |
| 4255–4268 | 14 | `cycle_read_aloud_style` |
| 4270–4283 | 14 | `cycle_read_aloud_request_mode` |
| 4285–4296 | 12 | `adjust_read_aloud_chunk_target` |
| 4310–4333 | 24 | `set_read_aloud_follow` |
| 4335–4354 | 20 | `disable_read_aloud_follow_for_manual_scroll` |
| 4584–4589 | 6 | `open_read_aloud_panel` |
| 4591–4595 | 5 | `toggle_read_aloud_panel` |
| 4597–4606 | 10 | `close_read_aloud_panel` |
| 4608–4614 | 7 | `minimize_read_aloud_panel` |
| 4616–4626 | 11 | `jump_to_current_read_aloud_chunk` |
| 4628–4633 | 6 | `open_read_aloud_settings` |
| 4635–4638 | 4 | `close_read_aloud_settings` |
| 4640–4661 | 22 | `configure_read_aloud_plugin` |
| 4663–4680 | 18 | `read_aloud_status_label` |
| 4682–4750 | 69 | `read_aloud_buffer_debug_line` |
| 4752–4761 | 10 | `read_aloud_buffer_state_color` |
| 4763–4772 | 10 | `read_aloud_segment_state_color` |
| 4774–4802 | 29 | `read_aloud_timeline_bucket_color` |
| 4804–4854 | 51 | `read_aloud_recording_debug_line` |
| 4856–4873 | 18 | `start_read_aloud_plan` |
| 4875–4901 | 27 | `approve_pending_tts_consent` |
| 4903–4906 | 4 | `cancel_pending_tts_consent` |
| 4908–4954 | 47 | `ensure_current_read_aloud_visible` |
| 5110–5122 | 13 | `queue_read_aloud_window` |
| 5124–5148 | 25 | `prefetch_read_aloud_following` |
| 5150–5205 | 56 | `dispatch_read_aloud_segment` |
| 5317–5394 | 78 | `toggle_read_aloud` |
| 5396–5440 | 45 | `build_read_aloud_recording_request` |
| 5442–5447 | 6 | `start_read_aloud_render_job` |

</details>

_Showing 40 of 461 — raise `--max-rows` for the rest._

<a id="f8-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 1460–1460 | use | `landing::LandingWindow` | — | — |
| 1679–1679 | use | `settings::SettingsWindow` | — | — |
| 2940–3332 | struct | `WorkspaceWindow` | `struct WorkspaceWindow` | — |
| 3346–3741 | method | `new` | `pub fn new(init: WorkspaceInit, app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 33358–33372 | pub(crate) | fn | `word_range_utf16` | `pub(crate) fn word_range_utf16(value: &str, caret_utf16: usize) -> Range<usize>` |
| 33681–33700 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | `pub(crate) fn utf8_offset_for_utf16_in_str(text: &str, utf16: usize, prefer_after: bool) -> usize` |

<a id="f8-imports"></a>

### Imports

15 `use` declaration(s) expanding to 357 imported path(s), from 14 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `async_channel` | external | 2 | 83–83 |
| `caption` | external | 1 | 305–305 |
| `crate` | internal | 158 | 1–4 |
| `editor_page_math` | external | 1 | 656–656 |
| `editor_render` | external | 1 | 32035–32035 |
| `find_helpers` | external | 1 | 33059–33059 |
| `fmt` | external | 1 | 913–913 |
| `gpui` | external | 58 | 84–84 |
| `inkvault_core` | external | 105 | 94–94 |
| `inkvault_search_index` | external | 12 | 137–137 |
| `landing` | external | 1 | 1460–1460 |
| `settings` | external | 1 | 1679–1679 |
| `std` | std | 14 | 142–142 |
| `table_layout` | external | 1 | 32032–32032 |

<details><summary>Every imported path</summary>

**`async_channel`** — external

- L83 — `async_channel::Receiver`
- L83 — `async_channel::Sender`

**`caption`** — external

- L305 — `caption::*`

**`crate`** — internal

- L1 — `crate::platform::media_session::MediaSession`
- L1 — `crate::platform::media_session::MediaSessionEvent`
- L1 — `crate::platform::media_session::MediaSessionMetadata`
- L1 — `crate::platform::media_session::MediaSessionPlayback`
- L4 — `crate::app_events::AppEvent`
- L4 — `crate::bootstrap::self`
- L4 — `crate::bootstrap::WorkspaceInit`
- L4 — `crate::commands::*`
- L4 — `crate::find_in_file::FindRequest`
- L4 — `crate::find_in_file::FindResult`
- L4 — `crate::find_in_file::FindWorker`
- L4 — `crate::find_in_file::replacement_edits`
- L4 — `crate::font_catalog::FontCatalogWorker`
- L4 — `crate::font_catalog::with_recommended_fonts`
- L4 — `crate::git::GitRepoState`
- L4 — `crate::git::GitRequest`
- L4 — `crate::git::GitResult`
- L4 — `crate::git::GitWorker`
- L4 — `crate::inline_image::InlineImageCache`
- L4 — `crate::inline_image::InlineImageOwner`
- L4 — `crate::inline_image::InlineImageRequest`
- L4 — `crate::inline_image::InlineImageState`
- L4 — `crate::inline_image::InlineImageWorker`
- L4 — `crate::inline_image::supported_data_image_target`
- L4 — `crate::minimap::MinimapRequest`
- L4 — `crate::minimap::MinimapSnapshot`
- L4 — `crate::minimap::MinimapWorker`
- L4 — `crate::models::ActiveGitFileStatus`
- L4 — `crate::models::AppModel`
- L4 — `crate::models::EditScrollAnchor`
- L4 — `crate::models::EditorViewState`
- L4 — `crate::models::FindBarWidth`
- L4 — `crate::models::FindField`
- L4 — `crate::models::FindOptions`
- L4 — `crate::models::FindRevealAnchor`
- L4 — `crate::models::FindState`
- L4 — `crate::models::GitUiState`
- L4 — `crate::models::HistoricalPreview`
- L4 — `crate::models::PendingGitCommit`
- L4 — `crate::models::PendingSearchJump`
- L4 — `crate::models::SPOTLIGHT_FIELD_ANCHOR`
- L4 — `crate::models::SearchMode`
- L4 — `crate::models::SearchResultRow`
- L4 — `crate::models::SearchResultRowKind`
- L4 — `crate::models::SearchState`
- L4 — `crate::models::TabId`
- L4 — `crate::models::VaultModel`
- L4 — `crate::models::WorkspaceBlockTarget`
- L4 — `crate::models::spotlight_results_surface_height`
- L4 — `crate::platform::paths::move_prompt_options`
- L4 — `crate::platform::paths::plugin_prompt_options`
- L4 — `crate::platform::paths::theme_prompt_options`
- L4 — `crate::platform::paths::vault_prompt_options`
- L4 — `crate::plugins::PluginCatalog`
- L4 — `crate::plugins::PluginRunRequest`
- L4 — `crate::plugins::PluginRunResult`
- L4 — `crate::plugins::PluginStore`
- L4 — `crate::plugins::PluginWorker`
- L4 — `crate::plugins::TransformInvocation`
- L4 — `crate::plugins::TransformPlan`
- L4 — `crate::plugins::read_aloud::BufferItemState`
- L4 — `crate::plugins::read_aloud::PlaybackStatus`
- L4 — `crate::plugins::read_aloud::READ_ALOUD_BASE_PREFETCH_AHEAD`
- L4 — `crate::plugins::read_aloud::READ_ALOUD_SLOW_PREFETCH_AHEAD`
- L4 — `crate::plugins::read_aloud::ReadAloudRecorder`
- L4 — `crate::plugins::read_aloud::ReadAloudState`
- L4 — `crate::plugins::read_aloud::ReadAloudWorker`
- L4 — `crate::plugins::read_aloud::RecordingRequest`
- L4 — `crate::plugins::read_aloud::RecordingState`
- L4 — `crate::plugins::read_aloud::RecordingStatus`
- L4 — `crate::plugins::read_aloud::SpeakEventKind`
- L4 — `crate::plugins::read_aloud::SpeakRequest`
- L4 — `crate::plugins::read_aloud::SpeechBackend`
- L4 — `crate::plugins::tts_host::self`
- L4 — `crate::plugins::tts_host::PluginTtsBackend`
- L4 — `crate::render_telemetry::self`
- L4 — `crate::render_telemetry::Counter`
- L4 — `crate::render_telemetry::Stage`
- L4 — `crate::rich_clipboard`
- L4 — `crate::search_highlight::SearchHighlightRequest`
- L4 — `crate::search_highlight::SearchHighlightResult`
- L4 — `crate::search_highlight::SearchHighlightWorker`
- L4 — `crate::spellcheck::SpellSuggestionRequest`
- L4 — `crate::spellcheck::SpellSuggestionResult`
- L4 — `crate::spellcheck::SpellcheckRequest`
- L4 — `crate::spellcheck::SpellcheckResult`
- L4 — `crate::spellcheck::SpellcheckWorker`
- L4 — `crate::spotlight::commands::SpotlightCommandAction`
- L4 — `crate::spotlight::commands::SpotlightCommandMatch`
- L4 — `crate::spotlight::frecency`
- L4 — `crate::spotlight::model::SpotlightItem`
- L4 — `crate::spotlight::model::SpotlightScope`
- L4 — `crate::spotlight::model::SpotlightScopeKind`
- L4 — `crate::theme`
- L4 — `crate::ui::conflict_banner::CONFLICT_COPY`
- L4 — `crate::ui::editor::EDITOR_BLANK_LINE_HEIGHT`
- L4 — `crate::ui::editor::EDITOR_BOTTOM_PADDING`
- L4 — `crate::ui::editor::EDITOR_FALLBACK_CH_EM`
- L4 — `crate::ui::editor::EDITOR_HIDDEN_LINE_HEIGHT`
- L4 — `crate::ui::editor::EDITOR_HORIZONTAL_PADDING`
- L4 — `crate::ui::editor::EDITOR_READABLE_COLUMNS`
- L4 — `crate::ui::editor::EDITOR_TOP_PADDING`
- L4 — `crate::ui::editor::readable_content_width`
- L4 — `crate::ui::editor_block`
- L4 — `crate::ui::file_tree::VisibleTreeRow`
- L4 — `crate::ui::file_tree::flat_files_with_manual_order`
- L4 — `crate::ui::file_tree::matching_rows_with_manual_order`
- L4 — `crate::ui::file_tree::move_manual_path_before`
- L4 — `crate::ui::file_tree::ordered_flat_file_paths`
- L4 — `crate::ui::file_tree::ordered_paths`
- L4 — `crate::ui::file_tree::visible_rows_with_manual_order`
- L4 — `crate::ui::filter_field::FilterField`
- L4 — `crate::ui::filter_field::FilterTarget`
- L4 — `crate::ui::icons`
- L4 — `crate::ui::quick_open::MAX_VISIBLE_RESULTS`
- L4 — `crate::ui::quick_open::MODAL_WIDTH`
- L4 — `crate::ui::right_pane::self`
- L4 — `crate::ui::right_pane::RightPaneContent`
- L4 — `crate::ui::search_panel::SEARCH_INPUT_HEIGHT`
- L4 — `crate::ui::search_panel::SEARCH_RESULT_HEIGHT`
- L4 — `crate::ui::search_panel::result_file_name`
- L4 — `crate::ui::search_panel::search_preview_excerpt`
- L4 — `crate::ui::search_panel::single_line_snippet`
- L4 — `crate::ui::search_panel::snippet_highlights`
- L4 — `crate::ui::shell::ACCENT`
- L4 — `crate::ui::shell::ACTIVE_SEARCH_MATCH_BG`
- L4 — `crate::ui::shell::BG_CODE`
- L4 — `crate::ui::shell::BG_EDITOR`
- L4 — `crate::ui::shell::BG_HOVER`
- L4 — `crate::ui::shell::BG_ROOT`
- L4 — `crate::ui::shell::BG_SELECTED`
- L4 — `crate::ui::shell::BG_SIDEBAR`
- L4 — `crate::ui::shell::BG_TAB`
- L4 — `crate::ui::shell::BG_TAB_ACTIVE`
- L4 — `crate::ui::shell::BG_TAB_BAR`
- L4 — `crate::ui::shell::BG_TAB_INACTIVE`
- L4 — `crate::ui::shell::BORDER`
- L4 — `crate::ui::shell::CODE`
- L4 — `crate::ui::shell::EDITOR_SELECTION_BG`
- L4 — `crate::ui::shell::ERROR`
- L4 — `crate::ui::shell::ICON`
- L4 — `crate::ui::shell::ICON_MUTED`
- L4 — `crate::ui::shell::LINK`
- L4 — `crate::ui::shell::READ_ALOUD_LINE_BG`
- L4 — `crate::ui::shell::SCROLLBAR_THUMB`
- L4 — `crate::ui::shell::SEARCH_MATCH_BG`
- L4 — `crate::ui::shell::SEARCH_MATCH_OUTLINE`
- L4 — `crate::ui::shell::SUCCESS`
- L4 — `crate::ui::shell::TEXT`
- L4 — `crate::ui::shell::TEXT_CHROME`
- L4 — `crate::ui::shell::TEXT_MUTED`
- L4 — `crate::ui::shell::UI_FONT_FAMILY`
- L4 — `crate::ui::shell::WARNING`
- L4 — `crate::ui::sidebar::FLAT_TWO_LINE_ROW_HEIGHT`
- L4 — `crate::ui::sidebar::SIDEBAR_TOOLBAR_HEIGHT`
- L4 — `crate::ui::sidebar::TREE_ROW_HEIGHT`
- L4 — `crate::ui::status_bar::save_label`
- L4 — `crate::ui::tab_bar::tab_label`

**`editor_page_math`** — external

- L656 — `editor_page_math::*`

**`editor_render`** — external

- L32035 — `editor_render::*`

**`find_helpers`** — external

- L33059 — `find_helpers::*`

**`fmt`** — external

- L913 — `fmt::*`

**`gpui`** — external

- L84 — `gpui::AnyElement`
- L84 — `gpui::AnyWindowHandle`
- L84 — `gpui::App`
- L84 — `gpui::AppContext`
- L84 — `gpui::BorderStyle`
- L84 — `gpui::Bounds`
- L84 — `gpui::ClipboardItem`
- L84 — `gpui::Context`
- L84 — `gpui::Corners`
- L84 — `gpui::CursorStyle`
- L84 — `gpui::DefiniteLength`
- L84 — `gpui::Edges`
- L84 — `gpui::ElementInputHandler`
- L84 — `gpui::Entity`
- L84 — `gpui::EntityInputHandler`
- L84 — `gpui::FocusHandle`
- L84 — `gpui::Focusable`
- L84 — `gpui::FontWeight`
- L84 — `gpui::HighlightStyle`
- L84 — `gpui::Hsla`
- L84 — `gpui::KeyDownEvent`
- L84 — `gpui::ListAlignment`
- L84 — `gpui::ListOffset`
- L84 — `gpui::ListScrollEvent`
- L84 — `gpui::ListState`
- L84 — `gpui::MouseButton`
- L84 — `gpui::MouseDownEvent`
- L84 — `gpui::MouseMoveEvent`
- L84 — `gpui::MouseUpEvent`
- L84 — `gpui::Pixels`
- L84 — `gpui::Point`
- L84 — `gpui::Render`
- L84 — `gpui::Rgba`
- L84 — `gpui::ScrollWheelEvent`
- L84 — `gpui::ShapedLine`
- L84 — `gpui::SharedString`
- L84 — `gpui::StatefulInteractiveElement`
- L84 — `gpui::StyledText`
- L84 — `gpui::TextAlign`
- L84 — `gpui::TextLayout`
- L84 — `gpui::TextRun`
- L84 — `gpui::Timer`
- L84 — `gpui::UTF16Selection`
- L84 — `gpui::WeakEntity`
- L84 — `gpui::Window`
- L84 — `gpui::WindowControlArea`
- L84 — `gpui::canvas`
- L84 — `gpui::div`
- L84 — `gpui::fill`
- L84 — `gpui::font`
- L84 — `gpui::img`
- L84 — `gpui::list`
- L84 — `gpui::outline`
- L84 — `gpui::prelude::*`
- L84 — `gpui::px`
- L84 — `gpui::relative`
- L84 — `gpui::rems`
- L84 — `gpui::size`

**`inkvault_core`** — external

- L94 — `inkvault_core::DocumentId`
- L94 — `inkvault_core::FileId`
- L94 — `inkvault_core::Revision`
- L94 — `inkvault_core::SourceOffset`
- L94 — `inkvault_core::Utf16Offset`
- L94 — `inkvault_core::VaultRelativePath`
- L94 — `inkvault_core::display_map::CodeBlockPart`
- L94 — `inkvault_core::display_map::DisplayMap`
- L94 — `inkvault_core::display_map::MarkdownTableAlignment`
- L94 — `inkvault_core::display_map::MarkdownTableColumns`
- L94 — `inkvault_core::display_map::MarkdownTableRowKind`
- L94 — `inkvault_core::display_map::VisualBlock`
- L94 — `inkvault_core::display_map::distribute_table_column_widths`
- L94 — `inkvault_core::display_map::inline_reveal_spans_at`
- L94 — `inkvault_core::display_map::visible_byte_to_source`
- L94 — `inkvault_core::document::CoordinateMapper`
- L94 — `inkvault_core::document::Document`
- L94 — `inkvault_core::document::EditOutcome`
- L94 — `inkvault_core::document::EditorAdapter`
- L94 — `inkvault_core::document::SourceTextEdit`
- L94 — `inkvault_core::document::encode_utf8`
- L94 — `inkvault_core::document::load_note_file`
- L94 — `inkvault_core::external_workspace::DocumentLanguage`
- L94 — `inkvault_core::external_workspace::ExternalEntry`
- L94 — `inkvault_core::external_workspace::ExternalFileStatus`
- L94 — `inkvault_core::external_workspace::ExternalWorkspaceSession`
- L94 — `inkvault_core::external_workspace::create_unsourced_mirror_entry`
- L94 — `inkvault_core::external_workspace::discard_external_entry`
- L94 — `inkvault_core::external_workspace::display_name_from_source`
- L94 — `inkvault_core::external_workspace::export_external_entry`
- L94 — `inkvault_core::external_workspace::export_external_entry_to`
- L94 — `inkvault_core::external_workspace::external_workspace_root`
- L94 — `inkvault_core::external_workspace::prepare_external_workspace`
- L94 — `inkvault_core::external_workspace::remove_external_entry_if_safe`
- L94 — `inkvault_core::external_workspace::reobserve_external_existence`
- L94 — `inkvault_core::external_workspace::save_external_session`
- L94 — `inkvault_core::links::LinkResolution`
- L94 — `inkvault_core::links::external_link_at`
- L94 — `inkvault_core::links::internal_link_at`
- L94 — `inkvault_core::links::resolve_wikilink`
- L94 — `inkvault_core::markdown::OutlineHeading`
- L94 — `inkvault_core::markdown::active_outline_index`
- L94 — `inkvault_core::markdown::source_line_index_at`
- L94 — `inkvault_core::quick_open::PathItem`
- L94 — `inkvault_core::quick_open::PathItemKind`
- L94 — `inkvault_core::save::ConflictObservation`
- L94 — `inkvault_core::save::ConflictToken`
- L94 — `inkvault_core::save::ContentFingerprint`
- L94 — `inkvault_core::save::SaveBase`
- L94 — `inkvault_core::save::SaveFailure`
- L94 — `inkvault_core::save::SaveIntent`
- L94 — `inkvault_core::save::SaveRequest`
- L94 — `inkvault_core::save::SaveResult`
- L94 — `inkvault_core::save::SaveState`
- L94 — `inkvault_core::save::SaveWorker`
- L94 — `inkvault_core::save::worker::write_copy_atomic`
- L94 — `inkvault_core::session::AppSettings`
- L94 — `inkvault_core::session::DEFAULT_CODE_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_EDITOR_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_EDITOR_FONT_SIZE`
- L94 — `inkvault_core::session::DEFAULT_TREE_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_TREE_FONT_SIZE`
- L94 — `inkvault_core::session::DEFAULT_UI_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_UI_FONT_SIZE`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_MAX`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_MIN`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_STEP`
- L94 — `inkvault_core::session::MinimapMode`
- L94 — `inkvault_core::session::RightPaneMode`
- L94 — `inkvault_core::session::SIDEBAR_DEFAULT_WIDTH`
- L94 — `inkvault_core::session::SIDEBAR_MAX_WIDTH`
- L94 — `inkvault_core::session::SIDEBAR_MIN_WIDTH`
- L94 — `inkvault_core::session::SettingsSectionPreference`
- L94 — `inkvault_core::session::ThemeModePreference`
- L94 — `inkvault_core::session::ThemeSelection`
- L94 — `inkvault_core::session::TreeSortMode`
- L94 — `inkvault_core::session::UI_ZOOM_MAX`
- L94 — `inkvault_core::session::UI_ZOOM_MIN`
- L94 — `inkvault_core::session::VaultSession`
- L94 — `inkvault_core::session::next_read_aloud_style`
- L94 — `inkvault_core::session::read_aloud_style_label`
- L94 — `inkvault_core::session::save_settings`
- L94 — `inkvault_core::session::save_vault_session`
- L94 — `inkvault_core::speech::SpeechChunkPolicy`
- L94 — `inkvault_core::speech::build_speech_plan_with_policy`
- L94 — `inkvault_core::vault::TreeLabelColor`
- L94 — `inkvault_core::vault::VaultDecorations`
- L94 — `inkvault_core::vault::VaultDelta`
- L94 — `inkvault_core::vault::VaultMetadata`
- L94 — `inkvault_core::vault::VaultNode`
- L94 — `inkvault_core::vault::VaultNodeKind`
- L94 — `inkvault_core::vault::VaultPresentationSettings`
- L94 — `inkvault_core::vault::VaultTreeSnapshot`
- L94 — `inkvault_core::vault::VaultWatcher`
- L94 — `inkvault_core::vault::create_folder`
- L94 — `inkvault_core::vault::create_note`
- L94 — `inkvault_core::vault::full_reconcile`
- L94 — `inkvault_core::vault::full_reconcile_after_rename`
- L94 — `inkvault_core::vault::move_to`
- L94 — `inkvault_core::vault::move_to_trash`
- L94 — `inkvault_core::vault::reconcile_snapshot_after_known_rename`
- L94 — `inkvault_core::vault::rename`
- L94 — `inkvault_core::vault::save_metadata`
- L94 — `inkvault_core::vault::save_vault_decorations`
- L94 — `inkvault_core::vault::validate_rename_stem`

**`inkvault_search_index`** — external

- L137 — `inkvault_search_index::IndexCommand`
- L137 — `inkvault_search_index::IndexDocument`
- L137 — `inkvault_search_index::IndexExpectedDocument`
- L137 — `inkvault_search_index::IndexWriter`
- L137 — `inkvault_search_index::QueryInterpretationKind`
- L137 — `inkvault_search_index::SearchRequest`
- L137 — `inkvault_search_index::SearchScope`
- L137 — `inkvault_search_index::SearchWorker`
- L137 — `inkvault_search_index::SearchWorkerResult`
- L137 — `inkvault_search_index::keyboard_layout_alternative`
- L137 — `inkvault_search_index::query::locate_current_match`
- L137 — `inkvault_search_index::title_from_source`

**`landing`** — external

- L1460 — `landing::LandingWindow`

**`settings`** — external

- L1679 — `settings::SettingsWindow`

**`std`** — std

- L142 — `std::cell::Cell`
- L142 — `std::cell::RefCell`
- L142 — `std::collections::HashMap`
- L142 — `std::collections::HashSet`
- L142 — `std::collections::VecDeque`
- L142 — `std::ops::Range`
- L142 — `std::path::PathBuf`
- L142 — `std::rc::Rc`
- L142 — `std::sync::Arc`
- L142 — `std::thread`
- L142 — `std::time::Duration`
- L142 — `std::time::Instant`
- L142 — `std::time::SystemTime`
- L142 — `std::time::UNIX_EPOCH`

**`table_layout`** — external

- L32032 — `table_layout::*`

</details>

<a id="f8-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

5 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 5 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 887 | `debug_assert_eq!` | production | `selection_highlight_halves` |
| 896 | `debug_assert_eq!` | production | `selection_highlight_halves` |
| 9371 | `unreachable!` | production | `impl WorkspaceWindow::spawn_file_operation` |
| 11154 | `unreachable!` | production | `impl WorkspaceWindow::execute_spotlight_command` |
| 11389 | `unreachable!` | production | `impl WorkspaceWindow::maybe_dispatch_search` |

<a id="f8-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 1115 | 3.2% |
| Comment | 4233 | 12.3% |
| Code | 29044 | 84.4% |
| Total | 34392 | 100% |

- Inside a top-level item (attributes and doc comments included): **34105** (99.2%)
- Outside every top-level item: **287** — 252 blank, 35 comment, 0 code

**`//` comments directly above an item** — 7 block(s). Only `///` becomes a doc
attribute, so the AST does not see these and a tool that moves the item will leave them
behind. They are the item's de-facto doc comment.

| Lines | Above | Comment |
|---|---|---|
| 158–161 | `CARET_REVEAL_PRECISE_FRAMES` | // Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll. |
| 169–173 | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | // How often the managed Temporary-files workspace re-checks that its mirrors and their external |
| 175–178 | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | // The floor for the same check when it is triggered by the window becoming active. Activation is the |
| 183–188 | `SIDEBAR_RESIZE_GRAB_WIDTH` | // The sidebar's resize grab band. The visible affordance is the 1px sidebar border, but a 1px hit |
| 416–419 | `EDITOR_DRAG_AUTOSCROLL_BAND` | // Drag-selection edge autoscroll. The band is measured inward from the editor viewport edge: a |
| 423–425 | `EDITOR_LIST_OVERDRAW_PX` | // Roughly three editor rows on either side absorb wheel bursts without shaping an extra |
| 427–429 | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | // Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row |

**`//` comments that belong to no item** — 1 block(s), the file's own section dividers
and free-floating notes. They are the author's map; comparing them with the one above is
often the fastest way to find a section that has outgrown its comment.

| Lines | Comment |
|---|---|
| 1177–1182 | // GPUI 0.2.2 maps `text_ellipsis()` to its truncating text-overflow path. On macOS |

<a id="f8-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 669 methods over 27978 lines (81.4% of the file) at 3345–31322. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 34392 lines, 362 top-level items, 1083 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl Render for EditorSurface::render` is 764 lines** (32038–32801) with 31 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_settings_content` is 732 lines** (28881–29612) with 17 branches. Long and branchy: the body is doing several jobs at once.

5. **`impl WorkspaceWindow::render_context_menu` is 670 lines** (30334–31003) with 35 branches. Long and branchy: the body is doing several jobs at once.

6. **`impl WorkspaceWindow::render_read_aloud_launch_panel` is 642 lines** (26465–27106) with 23 branches. Long and branchy: the body is doing several jobs at once.

7. **`impl WorkspaceWindow::render_tree` is 523 lines** (20069–20591) with 28 branches. Long and branchy: the body is doing several jobs at once.

8. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

9. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f8-docs)

10. **`show_notice` is called from 68 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

11. **`impl WorkspaceWindow::render_tree` nests 11 deep** (20069–20591). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

12. **`impl WorkspaceWindow::render_flat_files` nests 10 deep** (20593–21087). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

13. **`impl WorkspaceWindow::render_tabbar` nests 10 deep** (24306–24530). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

14. **`impl WorkspaceWindow::apply_event` has 58 branches** (6161–6615). The number of paths through it is what a test has to cover.

15. **`impl WorkspaceWindow::on_key_down` has 53 branches** (8059–8370). The number of paths through it is what a test has to cover.

16. **`impl WorkspaceWindow::apply_git_result` has 51 branches** (14844–15221). The number of paths through it is what a test has to cover.

17. **7 name(s) are defined more than once in this file.** Every call-graph edge to them is ambiguous; they are also the first thing a reader stumbles on when searching for a name.

18. **Fewer than half of the documentable items are documented** (339 / 1068). In a file this size the doc comment is the only thing that survives a move.

19. **38 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

20. **18 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

21. **5 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f8-index"></a>

### Index A–Z

Every item, alphabetically. 1083 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | const | 260–260 | 1 | — | — |
| `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | const | 349–349 | 1 | — | — |
| `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | const | 351–356 | 6 | — | — |
| `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | const | 261–267 | 7 | — | — |
| `AUTOSAVE_DELAY` | const | 154–154 | 1 | — | — |
| `ActivityRailDragState` | struct | 1755–1760 | 6 | — | — |
| `ActivityRailItem` | struct | 1749–1753 | 5 | — | — |
| `ActivityRailPluginEntry` | type alias | 358–363 | 6 | — | — |
| `ActivityRailSection` | enum | 1743–1747 | 5 | — | — |
| `BASE_REM_SIZE` | const | 483–483 | 1 | — | — |
| `CARET_BLINK` | const | 157–157 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAME` | const | 164–164 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAMES` | const | 163–163 | 1 | — | — |
| `CARET_REVEAL_PRECISE_FRAMES` | const | 162–162 | 1 | — | — |
| `CODE_COPY_CONFIRMATION_TTL` | const | 2913–2914 | 2 | — | — |
| `CODE_COPY_CONTROL_MIN_WIDTH` | const | 2916–2921 | 6 | — | — |
| `CONTEXT_MENU_SPELLING_ROWS` | const | 1567–1571 | 5 | — | — |
| `CONTEXT_MENU_SPELLING_ROW_IDS` | const | 1573–1581 | 9 | — | — |
| `CodeCopyConfirmation` | struct | 2900–2911 | 12 | — | — |
| `ContextMenuSpelling` | struct | 1550–1565 | 16 | — | — |
| `ContextMenuState` | struct | 1542–1548 | 7 | — | — |
| `ContextMenuTarget` | enum | 1531–1540 | 10 | — | — |
| `ControlTooltip` | struct | 2740–2742 | 3 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_BAND` | const | 420–420 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | const | 421–421 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_TICK` | const | 422–422 | 1 | — | — |
| `EDITOR_FONT_SIZE_MAX` | const | 490–490 | 1 | — | — |
| `EDITOR_FONT_SIZE_MIN` | const | 487–489 | 3 | — | — |
| `EDITOR_FONT_SIZE_STEP` | const | 485–486 | 2 | — | — |
| `EDITOR_LIST_OVERDRAW_PX` | const | 426–426 | 1 | — | — |
| `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | const | 432–432 | 1 | — | — |
| `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | const | 430–430 | 1 | — | — |
| `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | const | 415–415 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAME` | const | 464–464 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAMES` | const | 454–463 | 10 | — | — |
| `EDITOR_SHAPED_LINE_CACHE_LIMIT` | const | 431–431 | 1 | — | — |
| `EDITOR_TABLE_METRICS_CACHE_LIMIT` | const | 433–435 | 3 | — | — |
| `EDITOR_TOOLBAR_CONTROL_GAP` | const | 279–279 | 1 | — | — |
| `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | const | 268–268 | 1 | — | — |
| `EVENT_PUMP` | const | 153–153 | 1 | — | — |
| `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | const | 179–179 | 1 | — | — |
| `EXTERNAL_EXISTENCE_POLL_INTERVAL` | const | 174–174 | 1 | — | — |
| `EditorBlockLayout` | struct | 2140–2151 | 12 | — | — |
| `EditorDragAutoscroll` | struct | 2197–2208 | 12 | — | — |
| `EditorFontMetricsCache` | struct | 2262–2268 | 7 | — | — |
| `EditorNumberShapeCache` | struct | 2321–2326 | 6 | — | — |
| `EditorNumberShapeCacheEntry` | struct | 2316–2319 | 4 | — | — |
| `EditorNumberShapeKey` | struct | 2309–2314 | 6 | — | — |
| `EditorPageTurn` | enum | 2881–2898 | 18 | — | — |
| `EditorPointerCellLayout` | struct | 2188–2195 | 8 | — | — |
| `EditorPointerRowLayout` | struct | 2171–2186 | 16 | — | — |
| `EditorPositionAuthority` | enum | 33798–33820 | 23 | — | — |
| `EditorPreparedBlockCache` | struct | 2284–2289 | 6 | — | — |
| `EditorPreparedBlockCacheEntry` | struct | 2279–2282 | 4 | — | — |
| `EditorPreparedBlockKey` | struct | 2270–2277 | 8 | — | — |
| `EditorScrollRequest` | struct | 2845–2879 | 35 | — | — |
| `EditorScrollbarFrameUnits` | struct | 33784–33796 | 13 | — | — |
| `EditorShapedLineCache` | struct | 2302–2307 | 6 | — | — |
| `EditorShapedLineCacheEntry` | struct | 2297–2300 | 4 | — | — |
| `EditorShapedLineKey` | struct | 2291–2295 | 5 | — | — |
| `EditorShapedLineLayout` | struct | 1829–1834 | 6 | — | — |
| `EditorSurface` | struct | 2606–2618 | 13 | — | — |
| `EditorTableMetrics` | struct | 2328–2333 | 6 | — | — |
| `EditorTableMetricsCache` | struct | 2341–2351 | 11 | — | — |
| `EditorTableMetricsEntry` | struct | 2335–2339 | 5 | — | — |
| `EditorTextLayout` | enum | 1895–1899 | 5 | — | — |
| `EditorTypographySignature` | struct | 2597–2604 | 8 | — | — |
| `ExpectedSelfRename` | struct | 1482–1487 | 6 | — | — |
| `ExternalClosePrompt` | struct | 1823–1827 | 5 | — | — |
| `FIND_BAR_ACTION_WIDTH` | const | 536–540 | 5 | — | — |
| `FIND_BAR_ALL_WIDTH` | const | 567–572 | 6 | — | — |
| `FIND_BAR_COLUMNS` | const | 543–565 | 23 | — | — |
| `FIND_BAR_CONTROL_SIZE` | const | 517–521 | 5 | — | — |
| `FIND_BAR_EDGE_INSET` | const | 507–508 | 2 | — | — |
| `FIND_BAR_FIELD_COLUMN` | const | 541–542 | 2 | — | — |
| `FIND_BAR_GAP` | const | 531–532 | 2 | — | — |
| `FIND_BAR_MIN_WIDTH` | const | 502–506 | 5 | — | — |
| `FIND_BAR_OPTIONS_WIDTH` | const | 524–530 | 7 | — | — |
| `FIND_BAR_OPTION_GAP` | const | 533–535 | 3 | — | — |
| `FIND_BAR_OPTION_SIZE` | const | 522–523 | 2 | — | — |
| `FIND_BAR_STANDARD_WIDTH` | const | 495–501 | 7 | — | — |
| `FIND_BAR_WIDEN_STRIP_WIDTH` | const | 509–516 | 8 | — | — |
| `FIND_COUNT_ALPHA` | const | 591–596 | 6 | — | — |
| `FIND_COUNT_EMPTY_ALPHA` | const | 597–597 | 1 | — | — |
| `FIND_COUNT_PENDING_LABEL` | const | 616–622 | 7 | — | — |
| `FIND_END_OF_MATCHES_NOTICE` | const | 609–614 | 6 | — | — |
| `FIND_EVENT_ALPHA` | const | 598–598 | 1 | — | — |
| `FIND_EVENT_FADE` | const | 584–589 | 6 | — | — |
| `FIND_EVENT_TTL` | const | 581–582 | 2 | — | — |
| `FIND_FIELD_FONT_BASE` | const | 491–493 | 3 | — | — |
| `FIND_MATCH_CORNER_RADIUS` | const | 633–638 | 6 | — | — |
| `FIND_MATCH_OUTLINE_WIDTH` | const | 628–632 | 5 | — | — |
| `FIND_NO_MORE_ABOVE` | const | 626–626 | 1 | — | — |
| `FIND_NO_MORE_BELOW` | const | 623–625 | 3 | — | — |
| `FIND_REGEX_METACHARACTERS` | const | 600–607 | 8 | — | — |
| `FIND_START_OF_MATCHES_NOTICE` | const | 615–615 | 1 | — | — |
| `FLAT_PREVIEW_CACHE_MAX` | const | 240–245 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_AHEAD` | const | 233–238 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_BACK` | const | 226–231 | 6 | — | — |
| `FLAT_ROW_PREVIEW_MAX_CHARS` | const | 217–224 | 8 | — | — |
| `FLAT_TWO_LINE_LINE_HEIGHT` | const | 247–248 | 2 | — | — |
| `FLAT_TWO_LINE_PREVIEW_SCALE` | const | 250–252 | 3 | — | — |
| `FileOperationKind` | enum | 1771–1789 | 19 | — | — |
| `FileTooltipOverlay` | struct | 2766–2774 | 9 | — | — |
| `FileTooltipPlacement` | enum | 2760–2764 | 5 | — | — |
| `FileTooltipPreview` | struct | 2776–2785 | 10 | — | — |
| `FlatPreviewEntry` | struct | 1078–1090 | 13 | — | — |
| `FontSettingTarget` | enum | 1659–1665 | 7 | — | — |
| `GIT_CHANGES_REFRESH_INTERVAL` | const | 444–444 | 1 | — | — |
| `GIT_HISTORY_LIMIT` | const | 445–445 | 1 | — | — |
| `GIT_HISTORY_POPUP_GAP` | const | 414–414 | 1 | — | — |
| `GIT_STATUS_DELAY` | const | 443–443 | 1 | — | — |
| `GLYPHS` | const | 674–674 | 1 | — | `loading_spinner_glyph` |
| `GitRenameInFlight` | struct | 1523–1529 | 7 | — | — |
| `INDEX_HEALTH_RECHECK_DELAY` | const | 168–168 | 1 | — | — |
| `INLINE_TITLE_BOTTOM_PADDING` | const | 256–258 | 3 | — | — |
| `INLINE_TITLE_FONT_SCALE` | const | 254–254 | 1 | — | — |
| `INLINE_TITLE_ROW_HEIGHT` | const | 255–255 | 1 | — | — |
| `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | const | 166–166 | 1 | — | — |
| `LinkDestination` | enum | 3334–3343 | 10 | — | — |
| `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | const | 335–348 | 14 | — | — |
| `MINIMAP_AUTO_LINE_THRESHOLD` | const | 448–448 | 1 | — | — |
| `MINIMAP_DRAG_THRESHOLD_PX` | const | 451–451 | 1 | — | — |
| `MINIMAP_RETRY_DELAY` | const | 447–447 | 1 | — | — |
| `MINIMAP_UPDATE_DELAY` | const | 446–446 | 1 | — | — |
| `MINIMAP_WHEEL_LINE_PX` | const | 449–449 | 1 | — | — |
| `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | const | 450–450 | 1 | — | — |
| `MinimapPointerGesture` | struct | 1713–1720 | 8 | — | — |
| `NORMAL_TOPBAR_HEIGHT` | const | 280–287 | 8 | — | — |
| `NavigationDisposition` | enum | 1600–1604 | 5 | — | — |
| `PAGE_SCROLL_HISTORY_LIMIT` | const | 480–482 | 3 | — | — |
| `PAGE_SCROLL_OVERLAP_LINES` | const | 465–479 | 15 | — | — |
| `PendingEditorBlockLayout` | struct | 2210–2222 | 13 | — | — |
| `PendingFileOperation` | struct | 1811–1815 | 5 | — | — |
| `PendingGitRenameDecision` | struct | 1510–1521 | 12 | — | — |
| `PendingReadAloudDocumentChange` | struct | 2837–2843 | 7 | — | — |
| `PendingRenamePreview` | struct | 1489–1508 | 20 | — | — |
| `PendingSpellSuggestion` | struct | 1583–1587 | 5 | — | — |
| `PendingTransformPreview` | struct | 2236–2242 | 7 | — | — |
| `PendingTtsAction` | enum | 2828–2835 | 8 | — | — |
| `PendingTtsConsent` | struct | 2822–2826 | 5 | — | — |
| `PendingVaultSwitch` | struct | 1817–1821 | 5 | — | — |
| `PluginCommandChoice` | struct | 2244–2248 | 5 | — | — |
| `PluginCommandPicker` | struct | 2250–2260 | 11 | — | — |
| `QueuedTtsRender` | struct | 2815–2820 | 6 | — | — |
| `RAIL_BUTTON_SIZE` | const | 316–321 | 6 | — | — |
| `RAIL_HORIZONTAL_PADDING` | const | 324–324 | 1 | — | — |
| `RAIL_ICON_SIZE` | const | 322–322 | 1 | — | — |
| `RAIL_ITEM_GAP` | const | 323–323 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_ALPHA` | const | 333–333 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_HEIGHT` | const | 332–332 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_WIDTH` | const | 326–331 | 6 | — | — |
| `READ_ALOUD_TIMELINE_BUCKETS` | const | 26635–26635 | 1 | — | `impl WorkspaceWindow::render_read_aloud_launch_panel` |
| `RenameEdit` | struct | 1469–1480 | 12 | — | — |
| `RenameSurface` | enum | 1462–1467 | 6 | — | — |
| `RenameWordClass` | enum | 33301–33306 | 6 | — | — |
| `ReplaceUndoReveal` | struct | 2923–2938 | 16 | — | — |
| `SCROLLBAR_INSET` | const | 180–180 | 1 | — | — |
| `SCROLLBAR_MIN_THUMB` | const | 182–182 | 1 | — | — |
| `SCROLLBAR_WIDTH` | const | 181–181 | 1 | — | — |
| `SCROLL_TO_TOP_FRAME` | const | 453–453 | 1 | — | — |
| `SCROLL_TO_TOP_FRAMES` | const | 452–452 | 1 | — | — |
| `SEARCH_DELAY` | const | 155–155 | 1 | — | — |
| `SEARCH_MIN_INDEXED_QUERY_CHARS` | const | 407–413 | 7 | — | — |
| `SESSION_WRITE_DELAY` | const | 165–165 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_INSET` | const | 213–213 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_RESERVE` | const | 214–215 | 2 | — | — |
| `SIDEBAR_FILTER_CLEAR_SIZE` | const | 206–212 | 7 | — | — |
| `SIDEBAR_FILTER_HEIGHT` | const | 193–204 | 12 | — | — |
| `SIDEBAR_FILTER_INPUT_HEIGHT` | const | 205–205 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_GROUP` | const | 191–191 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_OUTSIDE` | const | 190–190 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_WIDTH` | const | 189–189 | 1 | — | — |
| `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | const | 167–167 | 1 | — | — |
| `SPINNER_GLYPH_STEP` | const | 658–664 | 7 | — | — |
| `SPOTLIGHT_CONTENT_DELAY` | const | 156–156 | 1 | — | — |
| `STATUS_BAR_HEIGHT` | const | 309–314 | 6 | — | — |
| `ScrollbarDrag` | struct | 1707–1711 | 5 | — | — |
| `ScrollbarKind` | enum | 1697–1705 | 9 | — | — |
| `SettingsSection` | enum | 1606–1616 | 11 | — | — |
| `SidebarFileView` | enum | 1722–1726 | 5 | — | — |
| `SidebarFilterState` | type alias | 1762–1769 | 8 | — | — |
| `SidebarPanelMode` | enum | 1728–1733 | 6 | — | — |
| `SpellSuggestionMenu` | struct | 1589–1598 | 10 | — | — |
| `TABBAR_HEIGHT` | const | 307–307 | 1 | — | — |
| `TABLE_CELL_PADDING_X` | const | 436–437 | 2 | — | — |
| `TABLE_CELL_RULE_WIDTH` | const | 438–439 | 2 | — | — |
| `TABLE_ROW_EDGE_WIDTH` | const | 440–441 | 2 | — | — |
| `TAB_LABEL_TINT_ALPHA` | const | 817–824 | 8 | — | — |
| `TAB_LABEL_TINT_ALPHA_ACTIVE` | const | 825–825 | 1 | — | — |
| `TOOLTIP_PREVIEW_LINE_CHARS` | const | 640–645 | 6 | — | — |
| `TOPBAR_CONTROL_HEIGHT` | const | 277–277 | 1 | — | — |
| `TOPBAR_CONTROL_WIDTH` | const | 269–276 | 8 | — | — |
| `TOPBAR_ICON_SIZE` | const | 278–278 | 1 | — | — |
| `TOP_CHROME_COLLAPSED_WIDTH` | const | 400–405 | 6 | — | — |
| `TRANSFORM_PREVIEW_OVERDRAW_PX` | const | 442–442 | 1 | — | — |
| `TREE_DRAG_THRESHOLD_PX` | const | 259–259 | 1 | — | — |
| `TREE_LABEL_OPTIONS` | const | 795–803 | 9 | — | — |
| `TreeDragState` | struct | 1735–1741 | 7 | — | — |
| `TreeProjectionCache` | struct | 2714–2721 | 8 | — | — |
| `TtsRenderQueueTooltip` | struct | 2787–2789 | 3 | — | — |
| `UI_ZOOM_STEP` | const | 484–484 | 1 | — | — |
| `WINDOWS_CAPTION_BUTTON_WIDTH` | const | 288–295 | 8 | — | — |
| `WINDOWS_FLOATING_CAPTION_HEIGHT` | const | 296–302 | 7 | — | — |
| `WorkspaceWindow` | struct | 2940–3332 | 393 | pub | — |
| `_` | const | 574–579 | 6 | — | — |
| `accept_search_suggestion` | method | 10661–10675 | 15 | — | `impl WorkspaceWindow` |
| `activate_global_search` | method | 17938–17961 | 24 | — | `impl WorkspaceWindow` |
| `activate_outline_heading` | method | 22272–22309 | 38 | — | `impl WorkspaceWindow` |
| `activate_search_result_row` | method | 23574–23593 | 20 | — | `impl WorkspaceWindow` |
| `activate_search_selection` | method | 11171–11283 | 113 | — | `impl WorkspaceWindow` |
| `activate_tab_flow` | method | 7505–7536 | 32 | — | `impl WorkspaceWindow` |
| `active_caret_is_far_offscreen` | method | 8514–8553 | 40 | — | `impl WorkspaceWindow` |
| `active_caret_popup_anchor` | method | 11798–11812 | 15 | — | `impl WorkspaceWindow` |
| `active_document_file_name` | method | 5862–5870 | 9 | — | `impl WorkspaceWindow` |
| `active_filter_target` | method | 10017–10026 | 10 | — | `impl WorkspaceWindow` |
| `active_git_file_changed` | method | 24629–24642 | 14 | — | `impl WorkspaceWindow` |
| `activity_rail_insertion_line_for` | method | 21443–21447 | 5 | — | `impl WorkspaceWindow` |
| `activity_rail_plugin_key` | fn | 723–725 | 3 | — | — |
| `adjust_font_size` | method | 28558–28576 | 19 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_chunk_target` | method | 4285–4296 | 12 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_speed` | method | 4248–4253 | 6 | — | `impl WorkspaceWindow` |
| `advance_pending_file_operation` | method | 9269–9283 | 15 | — | `impl WorkspaceWindow` |
| `advance_pending_git_commit` | method | 15344–15366 | 23 | — | `impl WorkspaceWindow` |
| `advance_pending_vault_switch` | method | 15979–15993 | 15 | — | `impl WorkspaceWindow` |
| `animate_editor_scroll_to_progress` | method | 17734–17791 | 58 | — | `impl WorkspaceWindow` |
| `animate_far_offscreen_enter_to_caret` | method | 8555–8599 | 45 | — | `impl WorkspaceWindow` |
| `apply_context_menu_spelling` | method | 12010–12031 | 22 | — | `impl WorkspaceWindow` |
| `apply_deferred_session_dirty` | method | 19451–19466 | 16 | — | `impl WorkspaceWindow` |
| `apply_editor_font_preset` | method | 28595–28605 | 11 | — | `impl WorkspaceWindow` |
| `apply_event` | method | 6161–6615 | 455 | — | `impl WorkspaceWindow` |
| `apply_find_replacement` | method | 12383–12485 | 103 | — | `impl WorkspaceWindow` |
| `apply_find_result` | method | 12674–12736 | 63 | — | `impl WorkspaceWindow` |
| `apply_git_result` | method | 14844–15221 | 378 | — | `impl WorkspaceWindow` |
| `apply_markdown_code_block` | method | 18194–18221 | 28 | — | `impl WorkspaceWindow` |
| `apply_markdown_heading` | method | 18170–18192 | 23 | — | `impl WorkspaceWindow` |
| `apply_markdown_separator` | method | 18143–18168 | 26 | — | `impl WorkspaceWindow` |
| `apply_markdown_wrap` | method | 18119–18141 | 23 | — | `impl WorkspaceWindow` |
| `apply_minimap_result` | method | 13287–13309 | 23 | — | `impl WorkspaceWindow` |
| `apply_pending_search_jump` | method | 11285–11334 | 50 | — | `impl WorkspaceWindow` |
| `apply_plugin_result` | method | 5992–6099 | 108 | — | `impl WorkspaceWindow` |
| `apply_reconciled_vault` | method | 6617–6689 | 73 | — | `impl WorkspaceWindow` |
| `apply_rename_pointer_press` | fn | 33374–33392 | 19 | — | — |
| `apply_save_result` | method | 15606–15884 | 279 | — | `impl WorkspaceWindow` |
| `apply_scrollbar_progress` | method | 17658–17732 | 75 | — | `impl WorkspaceWindow` |
| `apply_search_highlight_result` | method | 11654–11681 | 28 | — | `impl WorkspaceWindow` |
| `apply_search_input_history` | method | 10387–10397 | 11 | — | `impl WorkspaceWindow` |
| `apply_search_result` | method | 11467–11605 | 139 | — | `impl WorkspaceWindow` |
| `apply_selected_spell_suggestion` | method | 11990–12008 | 19 | — | `impl WorkspaceWindow` |
| `apply_spell_popup_result` | method | 11934–11988 | 55 | — | `impl WorkspaceWindow` |
| `apply_spell_suggestion_result` | method | 11925–11932 | 8 | — | `impl WorkspaceWindow` |
| `apply_spellcheck_result` | method | 11755–11796 | 42 | — | `impl WorkspaceWindow` |
| `apply_transform_preview` | method | 6120–6159 | 40 | — | `impl WorkspaceWindow` |
| `approve_pending_tts_consent` | method | 4875–4901 | 27 | — | `impl WorkspaceWindow` |
| `arm_pending_rename_preview` | method | 9297–9316 | 20 | — | `impl WorkspaceWindow` |
| `arm_scrollbar_drag` | method | 17627–17656 | 30 | — | `impl WorkspaceWindow` |
| `async_channel::{Receiver, Sender}` | use | 83–83 | 1 | — | `async_channel` |
| `attach_file_tooltip_preview` | method | 16706–16727 | 22 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 21449–21455 | 7 | — | `impl WorkspaceWindow` |
| `begin_editor_click_selection` | method | 7878–7915 | 38 | — | `impl WorkspaceWindow` |
| `begin_editor_selection` | method | 7837–7876 | 40 | — | `impl WorkspaceWindow` |
| `begin_external_remove_export` | method | 19961–19971 | 11 | — | `impl WorkspaceWindow` |
| `begin_file_operation` | method | 9194–9267 | 74 | — | `impl WorkspaceWindow` |
| `begin_file_tooltip` | method | 16660–16704 | 45 | — | `impl WorkspaceWindow` |
| `begin_filter_pointer` | method | 10113–10154 | 42 | — | `impl WorkspaceWindow` |
| `begin_find_field_pointer` | method | 25747–25776 | 30 | — | `impl WorkspaceWindow` |
| `begin_minimap_gesture` | method | 14407–14461 | 55 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 9470–9483 | 14 | — | `impl WorkspaceWindow` |
| `begin_open_vault` | method | 16083–16096 | 14 | — | `impl WorkspaceWindow` |
| `begin_rename_on` | method | 8819–8858 | 40 | — | `impl WorkspaceWindow` |
| `begin_rename_selected` | method | 8801–8817 | 17 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 17094–17102 | 9 | — | `impl WorkspaceWindow` |
| `begin_scrollbar_drag` | method | 17571–17593 | 23 | — | `impl WorkspaceWindow` |
| `begin_search_input_pointer` | method | 9912–9953 | 42 | — | `impl WorkspaceWindow` |
| `begin_search_result_tooltip` | method | 16746–16794 | 49 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 16994–16997 | 4 | — | `impl WorkspaceWindow` |
| `begin_trash` | method | 9525–9546 | 22 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 16335–16347 | 13 | — | `impl WorkspaceWindow` |
| `block` | method | 2154–2156 | 3 | — | `impl EditorBlockLayout` |
| `bounds` | method | 1916–1923 | 8 | — | `impl EditorTextLayout` |
| `bounds_for_range` | method | 31708–31804 | 97 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `build_read_aloud_recording_request` | method | 5396–5440 | 45 | — | `impl WorkspaceWindow` |
| `cancel_editor_scroll_tween` | method | 13720–13731 | 12 | — | `impl WorkspaceWindow` |
| `cancel_external_close_prompt` | method | 19903–19912 | 10 | — | `impl WorkspaceWindow` |
| `cancel_pending_caret_reveal` | method | 8505–8512 | 8 | — | `impl WorkspaceWindow` |
| `cancel_pending_file_operation_for` | method | 9285–9295 | 11 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 4903–4906 | 4 | — | `impl WorkspaceWindow` |
| `cancel_pending_vault_switch_for` | method | 15995–16005 | 11 | — | `impl WorkspaceWindow` |
| `cancel_read_aloud_render` | method | 5569–5587 | 19 | — | `impl WorkspaceWindow` |
| `cancel_transform_preview` | method | 6112–6118 | 7 | — | `impl WorkspaceWindow` |
| `caption` | mod | 304–304 | 1 | — | — |
| `caption::*` | use | 305–305 | 1 | — | `caption` |
| `capture_active_view_state` | method | 7578–7609 | 32 | — | `impl WorkspaceWindow` |
| `capture_edit_scroll_anchor` | method | 8445–8462 | 18 | — | `impl WorkspaceWindow` |
| `capture_live_view_state_if_changed` | method | 7611–7664 | 54 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_if_changed` | method | 19762–19774 | 13 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_model` | method | 19715–19760 | 46 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 12327–12332 | 6 | — | `impl WorkspaceWindow` |
| `caret_position_for_index` | method | 1962–1977 | 16 | — | `impl EditorTextLayout` |
| `caret_visibility_scroll_delta` | fn | 33486–33510 | 25 | — | — |
| `center_fixed_row_list_item` | fn | 34002–34009 | 8 | — | — |
| `centre_editor_list_on_top` | method | 13630–13644 | 15 | — | `impl WorkspaceWindow` |
| `centre_outline_row` | method | 22090–22107 | 18 | — | `impl WorkspaceWindow` |
| `centred_scroll_row_offset` | method | 13603–13628 | 26 | — | `impl WorkspaceWindow` |
| `character_count` | fn | 33086–33093 | 8 | — | — |
| `character_index_for_point` | method | 31806–31869 | 64 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `clamp_char_boundary` | fn | 33275–33284 | 10 | — | — |
| `clear_filter` | method | 10215–10222 | 8 | — | `impl WorkspaceWindow` |
| `clear_find_results` | method | 12762–12775 | 14 | — | `impl WorkspaceWindow` |
| `clear_read_aloud_render_queue` | method | 5589–5598 | 10 | — | `impl WorkspaceWindow` |
| `clear_search_highlights` | method | 12109–12118 | 10 | — | `impl WorkspaceWindow` |
| `clear_spellcheck_pass` | method | 11683–11691 | 9 | — | `impl WorkspaceWindow` |
| `close_find_in_file` | method | 12152–12162 | 11 | — | `impl WorkspaceWindow` |
| `close_git_preview` | method | 14580–14599 | 20 | — | `impl WorkspaceWindow` |
| `close_pending_tabs_for_document` | method | 18811–18832 | 22 | — | `impl WorkspaceWindow` |
| `close_read_aloud_panel` | method | 4597–4606 | 10 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 4635–4638 | 4 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 16986–16992 | 7 | — | `impl WorkspaceWindow` |
| `close_spotlight` | method | 10613–10632 | 20 | — | `impl WorkspaceWindow` |
| `close_tab` | method | 19071–19099 | 29 | — | `impl WorkspaceWindow` |
| `close_vault_switcher` | method | 16924–16933 | 10 | — | `impl WorkspaceWindow` |
| `code_block_copy_range` | fn | 33576–33601 | 26 | — | — |
| `code_block_rounding` | fn | 33549–33574 | 26 | — | — |
| `collapse_tree_button` | method | 22465–22527 | 63 | — | `impl WorkspaceWindow` |
| `commit_git_all` | method | 14745–14764 | 20 | — | `impl WorkspaceWindow` |
| `commit_git_change` | method | 14766–14792 | 27 | — | `impl WorkspaceWindow` |
| `commit_git_staged` | method | 14724–14743 | 20 | — | `impl WorkspaceWindow` |
| `commit_rename` | method | 9098–9192 | 95 | — | `impl WorkspaceWindow` |
| `compact_lru_if_needed` | method | 2433–2439 | 7 | — | `impl EditorPreparedBlockCache` |
| `compact_lru_if_needed` | method | 2502–2508 | 7 | — | `impl EditorShapedLineCache` |
| `compact_lru_if_needed` | method | 2571–2577 | 7 | — | `impl EditorNumberShapeCache` |
| `compact_single_line_preview` | fn | 33045–33056 | 12 | — | — |
| `configure_read_aloud_plugin` | method | 4640–4661 | 22 | — | `impl WorkspaceWindow` |
| `confirm_code_copy` | method | 4076–4109 | 34 | — | `impl WorkspaceWindow` |
| `confirm_external_close_save` | method | 19973–20067 | 95 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 18881–18889 | 9 | — | `impl WorkspaceWindow` |
| `copy_editor_selection` | method | 18273–18290 | 18 | — | `impl WorkspaceWindow` |
| `copy_filter_selection` | method | 10275–10281 | 7 | — | `impl WorkspaceWindow` |
| `copy_find_selection` | method | 12558–12565 | 8 | — | `impl WorkspaceWindow` |
| `copy_rename_selection` | method | 8984–8993 | 10 | — | `impl WorkspaceWindow` |
| `copy_search_input_selection` | method | 18381–18387 | 7 | — | `impl WorkspaceWindow` |
| `copy_vault_switcher_selection` | method | 18333–18339 | 7 | — | `impl WorkspaceWindow` |
| `crate::platform::media_session::{MediaSession, MediaSession…` | use | 1–3 | 3 | — | `crate::platform::media_session` |
| `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceIn…` | use | 4–82 | 79 | — | `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit}, commands::*, find_in_file::{FindRequest, FindResult, FindWorker, replacement_edits}, font_catalog::{FontCatalogWorker, with_recommended_fonts}, git::{GitRepoState, GitRequest, GitResult, GitWorker}, inline_image::{InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState, InlineImageWorker, supported_data_image_target}, minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker}, models::{ActiveGitFileStatus, AppModel, EditScrollAnchor, EditorViewState, FindBarWidth, FindField, FindOptions, FindRevealAnchor, FindState, GitUiState, HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind, SearchState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height}, platform::paths::{move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options}, plugins::{PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker, TransformInvocation, TransformPlan, read_aloud::{BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD, READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker, RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest, SpeechBackend}, tts_host::{self, PluginTtsBackend}}, render_telemetry::{self, Counter, Stage}, rich_clipboard, search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker}, spellcheck::{SpellSuggestionRequest, SpellSuggestionResult, SpellcheckRequest, SpellcheckResult, SpellcheckWorker}, spotlight::{commands::{SpotlightCommandAction, SpotlightCommandMatch}, frecency, model::{SpotlightItem, SpotlightScope, SpotlightScopeKind}}, theme, ui::{conflict_banner::CONFLICT_COPY, editor::{EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM, EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS, EDITOR_TOP_PADDING, readable_content_width}, editor_block, file_tree::{VisibleTreeRow, flat_files_with_manual_order, matching_rows_with_manual_order, move_manual_path_before, ordered_flat_file_paths, ordered_paths, visible_rows_with_manual_order}, filter_field::{FilterField, FilterTarget}, icons, quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH}, right_pane::{self, RightPaneContent}, search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, search_preview_excerpt, single_line_snippet, snippet_highlights}, shell::{ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, BG_EDITOR, BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG, ERROR, ICON, ICON_MUTED, LINK, READ_ALOUD_LINE_BG, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SEARCH_MATCH_OUTLINE, SUCCESS, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING}, sidebar::{FLAT_TWO_LINE_ROW_HEIGHT, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT}, status_bar::save_label, tab_bar` |
| `current_editor_top_source_line` | method | 14565–14578 | 14 | — | `impl WorkspaceWindow` |
| `current_search_len` | method | 10584–10590 | 7 | — | `impl WorkspaceWindow` |
| `cut_editor_selection` | method | 18292–18320 | 29 | — | `impl WorkspaceWindow` |
| `cut_filter_selection` | method | 10283–10290 | 8 | — | `impl WorkspaceWindow` |
| `cut_find_selection` | method | 12567–12579 | 13 | — | `impl WorkspaceWindow` |
| `cut_rename_selection` | method | 8995–9005 | 11 | — | `impl WorkspaceWindow` |
| `cut_search_input_selection` | method | 18389–18395 | 7 | — | `impl WorkspaceWindow` |
| `cut_vault_switcher_selection` | method | 18341–18351 | 11 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_model` | method | 4231–4246 | 16 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_provider` | method | 4187–4212 | 26 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_request_mode` | method | 4270–4283 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_style` | method | 4255–4268 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_voice` | method | 4214–4229 | 16 | — | `impl WorkspaceWindow` |
| `cycle_tab` | method | 18849–18863 | 15 | — | `impl WorkspaceWindow` |
| `default_rename_stem` | method | 9028–9064 | 37 | — | `impl WorkspaceWindow` |
| `delete_filter_text` | method | 10207–10213 | 7 | — | `impl WorkspaceWindow` |
| `delete_rename_selection` | fn | 33426–33434 | 9 | — | — |
| `delete_search_input_text` | method | 10452–10470 | 19 | — | `impl WorkspaceWindow` |
| `detach_removed_external_document` | method | 19801–19837 | 37 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_caret` | method | 4356–4398 | 43 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_scroll` | method | 4335–4354 | 20 | — | `impl WorkspaceWindow` |
| `disable_sidebar_follow_for_manual_scroll` | method | 19422–19449 | 28 | — | `impl WorkspaceWindow` |
| `discard_external_close_prompt` | method | 19914–19936 | 23 | — | `impl WorkspaceWindow` |
| `dispatch_git_commit` | method | 15263–15288 | 26 | — | `impl WorkspaceWindow` |
| `dispatch_git_rename_operation` | method | 9433–9468 | 36 | — | `impl WorkspaceWindow` |
| `dispatch_read_aloud_segment` | method | 5150–5205 | 56 | — | `impl WorkspaceWindow` |
| `display_name_for_path` | method | 10809–10813 | 5 | — | `impl WorkspaceWindow` |
| `display_name_for_search_path` | method | 10828–10833 | 6 | — | `impl WorkspaceWindow` |
| `display_path_item_detail` | method | 10835–10845 | 11 | — | `impl WorkspaceWindow` |
| `document_id_for_relative_path` | method | 19776–19783 | 8 | — | `impl WorkspaceWindow` |
| `document_language_for_path` | method | 10815–10826 | 12 | — | `impl WorkspaceWindow` |
| `drain_media_session_events` | method | 5218–5256 | 39 | — | `impl WorkspaceWindow` |
| `drain_open_requests` | method | 4505–4532 | 28 | — | `impl WorkspaceWindow` |
| `drop` | method | 31325–31352 | 28 | — | `impl Drop for WorkspaceWindow` |
| `edit_history` | method | 18578–18628 | 51 | — | `impl WorkspaceWindow` |
| `editor_accepts_platform_input` | method | 8372–8390 | 19 | — | `impl WorkspaceWindow` |
| `editor_block_for_offset` | method | 13690–13711 | 22 | — | `impl WorkspaceWindow` |
| `editor_block_has_dynamic_decorations` | fn | 31878–31906 | 29 | — | — |
| `editor_block_is_shaped_line_eligible` | fn | 31908–31922 | 15 | — | — |
| `editor_block_layout_for_line` | fn | 2159–2169 | 11 | — | — |
| `editor_block_line_height` | method | 17148–17160 | 13 | — | `impl WorkspaceWindow` |
| `editor_block_line_metric` | method | 17162–17173 | 12 | — | `impl WorkspaceWindow` |
| `editor_body_layout_local_byte` | fn | 33535–33547 | 13 | — | — |
| `editor_current_selection_range` | fn | 33626–33635 | 10 | — | — |
| `editor_drag_autoscroll_step` | fn | 33731–33760 | 30 | — | — |
| `editor_drag_autoscroll_velocity` | method | 7946–7955 | 10 | — | `impl WorkspaceWindow` |
| `editor_focus_mode_active` | method | 24644–24648 | 5 | — | `impl WorkspaceWindow` |
| `editor_is_historical_preview` | method | 14525–14534 | 10 | — | `impl WorkspaceWindow` |
| `editor_is_read_only` | method | 13202–13213 | 12 | — | `impl WorkspaceWindow` |
| `editor_measured_row_height` | method | 14017–14038 | 22 | — | `impl WorkspaceWindow` |
| `editor_offset_for_pointer` | fn | 33127–33142 | 16 | — | — |
| `editor_page_anchor_is_current` | method | 14223–14232 | 10 | — | `impl WorkspaceWindow` |
| `editor_page_base_line` | method | 14205–14221 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_controls_enabled` | method | 14330–14352 | 23 | — | `impl WorkspaceWindow` |
| `editor_page_down_target` | method | 14138–14164 | 27 | — | `impl WorkspaceWindow` |
| `editor_page_history_is_stale` | method | 14299–14309 | 11 | — | `impl WorkspaceWindow` |
| `editor_page_math` | mod | 655–655 | 1 | — | — |
| `editor_page_math::*` | use | 656–656 | 1 | — | `editor_page_math` |
| `editor_page_metric_row_height` | method | 13998–14015 | 18 | — | `impl WorkspaceWindow` |
| `editor_page_metric_target` | method | 14166–14203 | 38 | — | `impl WorkspaceWindow` |
| `editor_page_overlap_px` | method | 14040–14043 | 4 | — | `impl WorkspaceWindow` |
| `editor_page_path` | method | 14055–14085 | 31 | — | `impl WorkspaceWindow` |
| `editor_page_remembered_target` | method | 14234–14250 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_row_height` | method | 13980–13996 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_step_px` | method | 14045–14053 | 9 | — | `impl WorkspaceWindow` |
| `editor_page_target` | method | 14100–14136 | 37 | — | `impl WorkspaceWindow` |
| `editor_platform_replacement_range` | fn | 33512–33533 | 22 | — | — |
| `editor_pointer_row_for_point` | fn | 33095–33106 | 12 | — | — |
| `editor_pointer_row_for_selection` | fn | 33207–33228 | 22 | — | — |
| `editor_pointer_rows_are_current` | method | 14087–14098 | 12 | — | `impl WorkspaceWindow` |
| `editor_position_authority` | method | 17186–17193 | 8 | — | `impl WorkspaceWindow` |
| `editor_render` | mod | 32034–32034 | 1 | — | — |
| `editor_render::*` | use | 32035–32035 | 1 | — | `editor_render` |
| `editor_row_offset_in_block` | method | 13646–13688 | 43 | — | `impl WorkspaceWindow` |
| `editor_scroll_owned_by_hand` | method | 17175–17184 | 10 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_frame_units` | fn | 33822–33865 | 44 | — | — |
| `editor_scrollbar_observed_units` | method | 17259–17338 | 80 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_row_height` | method | 17136–17146 | 11 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_target_offset` | method | 17340–17422 | 83 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_units` | method | 17195–17257 | 63 | — | `impl WorkspaceWindow` |
| `editor_selection_anchor_offset` | fn | 33617–33624 | 8 | — | — |
| `editor_shaped_text_runs` | fn | 31924–31984 | 61 | — | — |
| `editor_source_line_is_on_screen` | method | 12922–12943 | 22 | — | `impl WorkspaceWindow` |
| `editor_source_offset_from_utf16` | fn | 33637–33660 | 24 | — | — |
| `editor_source_range_from_utf16` | fn | 33662–33669 | 8 | — | — |
| `editor_text_metrics` | method | 2674–2711 | 38 | — | `impl EditorSurface` |
| `editor_utf16_range_from_source` | fn | 33671–33679 | 9 | — | — |
| `effective_external_status` | fn | 926–935 | 10 | — | — |
| `end_editor_selection` | method | 7941–7944 | 4 | — | `impl WorkspaceWindow` |
| `end_file_tooltip` | method | 16729–16744 | 16 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 10180–10182 | 3 | — | `impl WorkspaceWindow` |
| `end_right_pane_resize` | method | 17126–17134 | 9 | — | `impl WorkspaceWindow` |
| `end_scrollbar_drag` | method | 17824–17835 | 12 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 9986–9988 | 3 | — | `impl WorkspaceWindow` |
| `end_sidebar_resize` | method | 17025–17032 | 8 | — | `impl WorkspaceWindow` |
| `enqueue_read_aloud_recording` | method | 5460–5472 | 13 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible` | method | 8601–8611 | 11 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible_after_edit` | method | 8613–8621 | 9 | — | `impl WorkspaceWindow` |
| `ensure_current_read_aloud_visible` | method | 4908–4954 | 47 | — | `impl WorkspaceWindow` |
| `ensure_manual_flat_file_order_seeded` | method | 16124–16144 | 21 | — | `impl WorkspaceWindow` |
| `ensure_manual_tree_order_seeded` | method | 16102–16122 | 21 | — | `impl WorkspaceWindow` |
| `ensure_note_loaded` | method | 7397–7432 | 36 | — | `impl WorkspaceWindow` |
| `enter_current_file_spotlight_scope` | method | 11090–11118 | 29 | — | `impl WorkspaceWindow` |
| `enter_sidebar_file_view` | method | 16554–16578 | 25 | — | `impl WorkspaceWindow` |
| `enter_spotlight_scope` | method | 11080–11088 | 9 | — | `impl WorkspaceWindow` |
| `estimate_read_aloud_offset` | method | 4444–4489 | 46 | — | `impl WorkspaceWindow` |
| `excerpt_around_ranges_to_width` | fn | 1297–1418 | 122 | — | — |
| `execute_spotlight_command` | method | 11131–11169 | 39 | — | `impl WorkspaceWindow` |
| `expand_tree_ancestors_for_file` | method | 19373–19398 | 26 | — | `impl WorkspaceWindow` |
| `expected_search_index_files` | method | 7128–7165 | 38 | — | `impl WorkspaceWindow` |
| `extend_editor_selection` | method | 7917–7939 | 23 | — | `impl WorkspaceWindow` |
| `extend_editor_selection_to_pointer` | method | 8038–8057 | 20 | — | `impl WorkspaceWindow` |
| `external_display_name_for_path` | method | 10801–10807 | 7 | — | `impl WorkspaceWindow` |
| `external_entry_needs_save_as` | fn | 937–950 | 14 | — | — |
| `external_entry_statuses` | method | 10728–10764 | 37 | — | `impl WorkspaceWindow` |
| `external_status_color` | fn | 952–974 | 23 | — | — |
| `external_status_control` | fn | 984–1051 | 68 | — | — |
| `external_status_has_dot` | fn | 976–982 | 7 | — | — |
| `file_id_for_document` | method | 5008–5014 | 7 | — | `impl WorkspaceWindow` |
| `filter_accepts_platform_input` | method | 10028–10030 | 3 | — | `impl WorkspaceWindow` |
| `filter_bounds_for` | method | 10044–10047 | 4 | — | `impl WorkspaceWindow` |
| `filter_field` | method | 10002–10008 | 7 | — | `impl WorkspaceWindow` |
| `filter_field_mut` | method | 10010–10015 | 6 | — | `impl WorkspaceWindow` |
| `filter_match_highlights` | fn | 1216–1248 | 33 | — | — |
| `filter_utf16_for_point` | method | 10049–10083 | 35 | — | `impl WorkspaceWindow` |
| `find_accepts_platform_input` | method | 12487–12491 | 5 | — | `impl WorkspaceWindow` |
| `find_field_slot` | fn | 647–653 | 7 | — | — |
| `find_field_text` | method | 25703–25709 | 7 | — | `impl WorkspaceWindow` |
| `find_helpers` | mod | 33058–33058 | 1 | — | — |
| `find_helpers::*` | use | 33059–33059 | 1 | — | `find_helpers` |
| `find_input_byte_for_point` | method | 25711–25745 | 35 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live` | method | 12515–12525 | 11 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live_for` | method | 12493–12513 | 21 | — | `impl WorkspaceWindow` |
| `find_query_mutated` | method | 12164–12177 | 14 | — | `impl WorkspaceWindow` |
| `find_replacement_edits` | method | 12358–12381 | 24 | — | `impl WorkspaceWindow` |
| `finish_activity_rail_gesture` | method | 21475–21501 | 27 | — | `impl WorkspaceWindow` |
| `finish_ime_composition` | method | 8392–8399 | 8 | — | `impl WorkspaceWindow` |
| `finish_minimap_gesture` | method | 14509–14523 | 15 | — | `impl WorkspaceWindow` |
| `finish_move_destination` | method | 9485–9523 | 39 | — | `impl WorkspaceWindow` |
| `finish_scroll_editor_to_top` | method | 25380–25400 | 21 | — | `impl WorkspaceWindow` |
| `finish_tree_drag` | method | 16367–16467 | 101 | — | `impl WorkspaceWindow` |
| `flat_node_display_name` | fn | 1053–1076 | 24 | — | — |
| `flat_preview_window` | fn | 1118–1133 | 16 | — | — |
| `flat_row_height` | method | 19581–19594 | 14 | — | `impl WorkspaceWindow` |
| `flat_row_preview` | fn | 1092–1116 | 25 | — | — |
| `fmt` | mod | 912–912 | 1 | — | — |
| `fmt::*` | use | 913–913 | 1 | — | `fmt` |
| `focus_editor_body_start` | method | 9066–9096 | 31 | — | `impl WorkspaceWindow` |
| `focus_filter` | method | 10085–10100 | 16 | — | `impl WorkspaceWindow` |
| `focus_find_field` | method | 25687–25701 | 15 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 31873–31875 | 3 | — | `impl Focusable for WorkspaceWindow` |
| `focus_mode_panel_transition` | fn | 34283–34301 | 19 | — | — |
| `follow_read_aloud_position` | method | 5016–5045 | 30 | — | `impl WorkspaceWindow` |
| `font_family_for_target` | method | 28549–28556 | 8 | — | `impl WorkspaceWindow` |
| `formatting_targets_editor` | method | 18084–18092 | 9 | — | `impl WorkspaceWindow` |
| `from_preference` | method | 1645–1656 | 12 | — | `impl SettingsSection` |
| `get` | method | 2354–2366 | 13 | — | `impl EditorTableMetricsCache` |
| `get_or_insert_with` | method | 2393–2431 | 39 | — | `impl EditorPreparedBlockCache` |
| `get_or_insert_with` | method | 2465–2500 | 36 | — | `impl EditorShapedLineCache` |
| `get_or_insert_with` | method | 2534–2569 | 36 | — | `impl EditorNumberShapeCache` |
| `git_history_date_label` | fn | 33603–33611 | 9 | — | — |
| `git_history_day_label` | fn | 33613–33615 | 3 | — | — |
| `gpui::{AnyElement, AnyWindowHandle, App, AppContext, Border…` | use | 84–93 | 10 | — | `gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyle, Bounds, ClipboardItem, Context, Corners, CursorStyle, DefiniteLength, Edges, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListScrollEvent, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine, SharedString, StatefulInteractiveElement, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity, Window, WindowControlArea, canvas, div, fill, font, img, list, outline, prelude` |
| `handle_external_deltas` | method | 6820–6913 | 94 | — | `impl WorkspaceWindow` |
| `handle_filter_key` | method | 10224–10273 | 50 | — | `impl WorkspaceWindow` |
| `handle_find_key` | method | 12179–12234 | 56 | — | `impl WorkspaceWindow` |
| `handle_global_search_key` | method | 9589–9659 | 71 | — | `impl WorkspaceWindow` |
| `handle_rename_key` | method | 8860–8982 | 123 | — | `impl WorkspaceWindow` |
| `handle_search_key` | method | 9576–9587 | 12 | — | `impl WorkspaceWindow` |
| `handle_spell_suggestion_key` | method | 12074–12107 | 34 | — | `impl WorkspaceWindow` |
| `handle_spotlight_key` | method | 10472–10582 | 111 | — | `impl WorkspaceWindow` |
| `handle_vault_switcher_key` | method | 9745–9839 | 95 | — | `impl WorkspaceWindow` |
| `head_cut` | fn | 1321–1341 | 21 | — | `excerpt_around_ranges_to_width` |
| `history_button` | method | 25162–25190 | 29 | — | `impl WorkspaceWindow` |
| `impl Drop for WorkspaceWindow` | trait impl | 31324–31353 | 30 | — | — |
| `impl EditorBlockLayout` | impl | 2153–2157 | 5 | — | — |
| `impl EditorNumberShapeCache` | impl | 2528–2595 | 68 | — | — |
| `impl EditorPreparedBlockCache` | impl | 2387–2457 | 71 | — | — |
| `impl EditorShapedLineCache` | impl | 2459–2526 | 68 | — | — |
| `impl EditorSurface` | impl | 2620–2712 | 93 | — | — |
| `impl EditorTableMetricsCache` | impl | 2353–2385 | 33 | — | — |
| `impl EditorTextLayout` | impl | 1901–2138 | 238 | — | — |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 31355–31870 | 516 | — | — |
| `impl FileOperationKind` | impl | 1791–1809 | 19 | — | — |
| `impl Focusable for WorkspaceWindow` | trait impl | 31872–31876 | 5 | — | — |
| `impl FontSettingTarget` | impl | 1667–1676 | 10 | — | — |
| `impl PendingEditorBlockLayout` | impl | 2224–2234 | 11 | — | — |
| `impl Render for ControlTooltip` | trait impl | 2744–2758 | 15 | — | — |
| `impl Render for EditorSurface` | trait impl | 32037–32802 | 766 | — | — |
| `impl Render for TtsRenderQueueTooltip` | trait impl | 2791–2813 | 23 | — | — |
| `impl Render for WorkspaceWindow` | trait impl | 32804–33043 | 240 | — | — |
| `impl SettingsSection` | impl | 1618–1657 | 40 | — | — |
| `impl WorkspaceWindow` | impl | 3345–31322 | 27978 | — | — |
| `index_document` | fn | 34215–34238 | 24 | — | — |
| `index_for_position` | method | 2117–2137 | 21 | — | `impl EditorTextLayout` |
| `initialize_git_repo` | method | 15223–15244 | 22 | — | `impl WorkspaceWindow` |
| `inkvault_core::{DocumentId, FileId, Revision, SourceOffset,…` | use | 94–136 | 43 | — | `inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath, display_map::{CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns, MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at, visible_byte_to_source}, document::{CoordinateMapper, Document, EditOutcome, EditorAdapter, SourceTextEdit, encode_utf8, load_note_file}, external_workspace::{DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession, create_unsourced_mirror_entry, discard_external_entry, display_name_from_source, export_external_entry, export_external_entry_to, external_workspace_root, prepare_external_workspace, remove_external_entry_if_safe, reobserve_external_existence, save_external_session}, links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink}, markdown::{OutlineHeading, active_outline_index, source_line_index_at}, quick_open::{PathItem, PathItemKind}, save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic}, session::{AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE, DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_STEP, MinimapMode, RightPaneMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection, TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, next_read_aloud_style, read_aloud_style_label, save_settings, save_vault_session}, speech::{SpeechChunkPolicy, build_speech_plan_with_policy}, vault` |
| `inkvault_search_index::{IndexCommand, IndexDocument, IndexE…` | use | 137–141 | 5 | — | `inkvault_search_index::{IndexCommand, IndexDocument, IndexExpectedDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope, SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query` |
| `insert` | method | 2368–2384 | 17 | — | `impl EditorTableMetricsCache` |
| `insert_find_text` | method | 12590–12597 | 8 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 19468–19516 | 49 | — | `impl WorkspaceWindow` |
| `invalidate_search_dispatch` | method | 10634–10644 | 11 | — | `impl WorkspaceWindow` |
| `is_markdown_path` | fn | 34379–34383 | 5 | — | — |
| `is_temporary_workspace` | method | 10717–10726 | 10 | — | `impl WorkspaceWindow` |
| `iteration27_rename_tests` | mod | 34391–34392 | 2 | — | — |
| `iteration33_table_layout_tests` | mod | 34388–34389 | 2 | — | — |
| `jump_scrollbar_from_pointer` | method | 17595–17625 | 31 | — | `impl WorkspaceWindow` |
| `jump_to_current_read_aloud_chunk` | method | 4616–4626 | 11 | — | `impl WorkspaceWindow` |
| `keep_mine` | method | 18970–18998 | 29 | — | `impl WorkspaceWindow` |
| `keep_read_aloud_plan_after_document_change` | method | 5727–5744 | 18 | — | `impl WorkspaceWindow` |
| `keystroke_attempts_edit` | method | 13215–13227 | 13 | — | `impl WorkspaceWindow` |
| `landing` | mod | 1459–1459 | 1 | — | — |
| `landing::LandingWindow` | use | 1460–1460 | 1 | pub | `landing` |
| `leave_spotlight_scope` | method | 11120–11129 | 10 | — | `impl WorkspaceWindow` |
| `len` | method | 1902–1907 | 6 | — | `impl EditorTextLayout` |
| `line_height` | method | 1909–1914 | 6 | — | `impl EditorTextLayout` |
| `live_find_matches` | method | 12527–12540 | 14 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 14536–14563 | 28 | — | `impl WorkspaceWindow` |
| `loading_spinner_glyph` | fn | 666–681 | 16 | — | — |
| `managed_mirror_forced_base` | method | 19938–19954 | 17 | — | `impl WorkspaceWindow` |
| `mark_decorations_dirty` | method | 19225–19227 | 3 | — | `impl WorkspaceWindow` |
| `mark_session_dirty` | method | 19143–19151 | 9 | — | `impl WorkspaceWindow` |
| `markdown_formatting_document` | method | 18094–18117 | 24 | — | `impl WorkspaceWindow` |
| `marked_text_range` | method | 31475–31512 | 38 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `match_centred_char_window` | fn | 1420–1457 | 38 | — | — |
| `match_row_segments` | fn | 1848–1893 | 46 | — | — |
| `maybe_auto_commit_git` | method | 14670–14696 | 27 | — | `impl WorkspaceWindow` |
| `maybe_autosave` | method | 15532–15553 | 22 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_find` | method | 12639–12672 | 34 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_git_changes` | method | 14628–14668 | 41 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_git_status` | method | 14794–14842 | 49 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_minimap` | method | 13311–13390 | 80 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search` | method | 11336–11465 | 130 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search_highlights` | method | 11607–11652 | 46 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_spellcheck` | method | 11693–11753 | 61 | — | `impl WorkspaceWindow` |
| `maybe_persist_decorations` | method | 19229–19287 | 59 | — | `impl WorkspaceWindow` |
| `maybe_persist_session` | method | 19153–19212 | 60 | — | `impl WorkspaceWindow` |
| `maybe_reconcile_index_health` | method | 7167–7395 | 229 | — | `impl WorkspaceWindow` |
| `measured_block_line_height` | fn | 33895–33925 | 31 | — | — |
| `minimap_band_geometry` | method | 14379–14393 | 15 | — | `impl WorkspaceWindow` |
| `minimap_band_scale` | method | 14354–14362 | 9 | — | `impl WorkspaceWindow` |
| `minimap_bottom_padding_units` | method | 13517–13528 | 12 | — | `impl WorkspaceWindow` |
| `minimap_effective_max_columns` | method | 13392–13398 | 7 | — | `impl WorkspaceWindow` |
| `minimap_pointer_ratio` | method | 14401–14405 | 5 | — | `impl WorkspaceWindow` |
| `minimap_scroll_progress` | method | 13503–13515 | 13 | — | `impl WorkspaceWindow` |
| `minimap_should_reserve` | method | 13400–13421 | 22 | — | `impl WorkspaceWindow` |
| `minimap_total_rows` | method | 14395–14399 | 5 | — | `impl WorkspaceWindow` |
| `minimap_viewport_rows` | method | 13423–13501 | 79 | — | `impl WorkspaceWindow` |
| `minimap_wheel_scroll_distance` | fn | 791–793 | 3 | — | — |
| `minimize_read_aloud_panel` | method | 4608–4614 | 7 | — | `impl WorkspaceWindow` |
| `move_filter_caret` | method | 10184–10186 | 3 | — | `impl WorkspaceWindow` |
| `move_filter_caret_to_edge` | method | 10188–10191 | 4 | — | `impl WorkspaceWindow` |
| `move_global_search_selection` | method | 10592–10611 | 20 | — | `impl WorkspaceWindow` |
| `move_read_aloud` | method | 5622–5656 | 35 | — | `impl WorkspaceWindow` |
| `move_search_input_caret` | method | 10326–10350 | 25 | — | `impl WorkspaceWindow` |
| `move_search_input_caret_to_edge` | method | 10352–10367 | 16 | — | `impl WorkspaceWindow` |
| `move_tab_by` | method | 18740–18758 | 19 | — | `impl WorkspaceWindow` |
| `move_vertical_caret_visual` | method | 8726–8799 | 74 | — | `impl WorkspaceWindow` |
| `navigate_find_match` | method | 12777–12827 | 51 | — | `impl WorkspaceWindow` |
| `navigate_history` | method | 7538–7576 | 39 | — | `impl WorkspaceWindow` |
| `navigate_to_file` | method | 7434–7484 | 51 | — | `impl WorkspaceWindow` |
| `new` | method | 2621–2638 | 18 | — | `impl EditorSurface` |
| `new` | method | 3346–3741 | 396 | pub | `impl WorkspaceWindow` |
| `new_folder_button` | method | 23203–23231 | 29 | — | `impl WorkspaceWindow` |
| `new_note_button` | method | 23173–23201 | 29 | — | `impl WorkspaceWindow` |
| `next_char_boundary` | fn | 33478–33484 | 7 | — | — |
| `next_git_auto_commit_interval` | fn | 915–924 | 10 | — | — |
| `next_stamp` | method | 2388–2391 | 4 | — | `impl EditorPreparedBlockCache` |
| `next_stamp` | method | 2460–2463 | 4 | — | `impl EditorShapedLineCache` |
| `next_stamp` | method | 2529–2532 | 4 | — | `impl EditorNumberShapeCache` |
| `normalize_editor_paste_text` | fn | 1184–1189 | 6 | — | — |
| `normalize_rename_stem` | fn | 34307–34309 | 3 | — | — |
| `normalized_search_input_utf16_range` | method | 9856–9862 | 7 | — | `impl WorkspaceWindow` |
| `normalized_vault_switcher_utf16_range` | method | 9665–9671 | 7 | — | `impl WorkspaceWindow` |
| `on_close_tab` | method | 18834–18839 | 6 | — | `impl WorkspaceWindow` |
| `on_copy` | method | 18483–18500 | 18 | — | `impl WorkspaceWindow` |
| `on_cut` | method | 18501–18518 | 18 | — | `impl WorkspaceWindow` |
| `on_find_in_file` | method | 13016–13018 | 3 | — | `impl WorkspaceWindow` |
| `on_insert_separator` | method | 18270–18272 | 3 | — | `impl WorkspaceWindow` |
| `on_keep_mine` | method | 19000–19002 | 3 | — | `impl WorkspaceWindow` |
| `on_key_down` | method | 8059–8370 | 312 | — | `impl WorkspaceWindow` |
| `on_new_folder` | method | 18870–18874 | 5 | — | `impl WorkspaceWindow` |
| `on_new_note` | method | 18865–18869 | 5 | — | `impl WorkspaceWindow` |
| `on_next_tab` | method | 18841–18843 | 3 | — | `impl WorkspaceWindow` |
| `on_open_link` | method | 13001–13014 | 14 | — | `impl WorkspaceWindow` |
| `on_open_settings` | method | 13035–13037 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault` | method | 16098–16100 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault_manager` | method | 13039–13046 | 8 | — | `impl WorkspaceWindow` |
| `on_paste` | method | 18519–18536 | 18 | — | `impl WorkspaceWindow` |
| `on_paste_plain_text` | method | 18537–18557 | 21 | — | `impl WorkspaceWindow` |
| `on_previous_tab` | method | 18845–18847 | 3 | — | `impl WorkspaceWindow` |
| `on_quick_open` | method | 17910–17937 | 28 | — | `impl WorkspaceWindow` |
| `on_read_aloud_next` | method | 5767–5769 | 3 | — | `impl WorkspaceWindow` |
| `on_read_aloud_next_paragraph` | method | 5778–5785 | 8 | — | `impl WorkspaceWindow` |
| `on_read_aloud_previous` | method | 5759–5766 | 8 | — | `impl WorkspaceWindow` |
| `on_read_aloud_previous_paragraph` | method | 5770–5777 | 8 | — | `impl WorkspaceWindow` |
| `on_redo` | method | 18075–18082 | 8 | — | `impl WorkspaceWindow` |
| `on_reload_disk` | method | 19029–19031 | 3 | — | `impl WorkspaceWindow` |
| `on_rename_selected` | method | 9565–9574 | 10 | — | `impl WorkspaceWindow` |
| `on_save_copy` | method | 19067–19069 | 3 | — | `impl WorkspaceWindow` |
| `on_save_note` | method | 18013–18065 | 53 | — | `impl WorkspaceWindow` |
| `on_search_all` | method | 17963–17965 | 3 | — | `impl WorkspaceWindow` |
| `on_select_all` | method | 18558–18577 | 20 | — | `impl WorkspaceWindow` |
| `on_stop_read_aloud` | method | 5786–5788 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_bold` | method | 18223–18225 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_code_block` | method | 18249–18256 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_editor_focus` | method | 16629–16636 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_find_replace` | method | 13020–13033 | 14 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_1` | method | 18258–18260 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_2` | method | 18262–18264 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_3` | method | 18266–18268 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_inline_code` | method | 18240–18247 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_italic` | method | 18227–18229 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_read_aloud` | method | 5751–5758 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_read_aloud_follow` | method | 5789–5796 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_sidebar` | method | 16638–16640 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_strikethrough` | method | 18231–18238 | 8 | — | `impl WorkspaceWindow` |
| `on_tree_click` | method | 7716–7746 | 31 | — | `impl WorkspaceWindow` |
| `on_tree_double_click` | method | 7763–7778 | 16 | — | `impl WorkspaceWindow` |
| `on_undo` | method | 18067–18074 | 8 | — | `impl WorkspaceWindow` |
| `on_zoom_in` | method | 13048–13052 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_out` | method | 13054–13058 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_reset` | method | 13060–13064 | 5 | — | `impl WorkspaceWindow` |
| `open_context_menu` | method | 7780–7786 | 7 | — | `impl WorkspaceWindow` |
| `open_empty_tab` | method | 7491–7503 | 13 | — | `impl WorkspaceWindow` |
| `open_find_in_file` | method | 12120–12129 | 10 | — | `impl WorkspaceWindow` |
| `open_find_replace` | method | 12131–12142 | 12 | — | `impl WorkspaceWindow` |
| `open_known_vault` | method | 16935–16942 | 8 | — | `impl WorkspaceWindow` |
| `open_link_at` | method | 12945–12999 | 55 | — | `impl WorkspaceWindow` |
| `open_plugin_command_picker_or_run` | method | 5824–5860 | 37 | — | `impl WorkspaceWindow` |
| `open_read_aloud_panel` | method | 4584–4589 | 6 | — | `impl WorkspaceWindow` |
| `open_read_aloud_settings` | method | 4628–4633 | 6 | — | `impl WorkspaceWindow` |
| `open_settings` | method | 16959–16984 | 26 | — | `impl WorkspaceWindow` |
| `open_tree_context_menu` | method | 7788–7802 | 15 | — | `impl WorkspaceWindow` |
| `open_vault_manager` | method | 16944–16957 | 14 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_plugin_commands` | method | 21415–21441 | 27 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_system_keys` | method | 21404–21413 | 10 | — | `impl WorkspaceWindow` |
| `ordered_visible_activity_rail_keys` | fn | 727–740 | 14 | — | — |
| `page_control` | method | 24738–24786 | 49 | — | `impl WorkspaceWindow` |
| `page_editor_viewport` | method | 13912–13978 | 67 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard` | method | 18413–18423 | 11 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_inner` | method | 18430–18464 | 35 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_literal` | method | 18425–18428 | 4 | — | `impl WorkspaceWindow` |
| `paste_filter_clipboard` | method | 10292–10300 | 9 | — | `impl WorkspaceWindow` |
| `paste_find_clipboard` | method | 12542–12556 | 15 | — | `impl WorkspaceWindow` |
| `paste_rename_clipboard` | method | 9007–9017 | 11 | — | `impl WorkspaceWindow` |
| `paste_search_input_clipboard` | method | 18397–18403 | 7 | — | `impl WorkspaceWindow` |
| `paste_vault_switcher_clipboard` | method | 18353–18361 | 9 | — | `impl WorkspaceWindow` |
| `path_is_within` | fn | 34303–34305 | 3 | — | — |
| `pause_read_aloud_clock` | method | 4421–4429 | 9 | — | `impl WorkspaceWindow` |
| `persist_app_settings` | method | 16507–16517 | 11 | — | `impl WorkspaceWindow` |
| `persist_vault_metadata` | method | 16469–16477 | 9 | — | `impl WorkspaceWindow` |
| `persist_vault_presentation` | method | 16479–16505 | 27 | — | `impl WorkspaceWindow` |
| `place_manual_flat_file_path_after` | method | 16271–16305 | 35 | — | `impl WorkspaceWindow` |
| `place_manual_tree_path_after` | method | 16217–16269 | 53 | — | `impl WorkspaceWindow` |
| `platform_edit_applied` | method | 8419–8443 | 25 | — | `impl WorkspaceWindow` |
| `plugin_manifest_color` | fn | 1681–1695 | 15 | — | — |
| `plugin_transform_preflight` | method | 5798–5822 | 25 | — | `impl WorkspaceWindow` |
| `plugin_tts_backend` | method | 4127–4148 | 22 | — | `impl WorkspaceWindow` |
| `pointer_cell_for_point` | fn | 33167–33190 | 24 | — | — |
| `pointer_cell_horizontal_distance` | fn | 33192–33205 | 14 | — | — |
| `pointer_row_vertical_distance` | fn | 33230–33241 | 12 | — | — |
| `position_for_index` | method | 1925–1937 | 13 | — | `impl EditorTextLayout` |
| `preference` | method | 1632–1643 | 12 | — | `impl SettingsSection` |
| `prefetch_read_aloud_following` | method | 5124–5148 | 25 | — | `impl WorkspaceWindow` |
| `prepare_editor_surface` | method | 25433–25601 | 169 | — | `impl WorkspaceWindow` |
| `prepare_search_result_rows` | method | 23457–23507 | 51 | — | `impl WorkspaceWindow` |
| `previous_char_boundary` | fn | 33469–33476 | 8 | — | — |
| `progress_message` | method | 1801–1808 | 8 | — | `impl FileOperationKind` |
| `projection_generation` | method | 2640–2650 | 11 | — | `impl EditorSurface` |
| `prune` | method | 2441–2456 | 16 | — | `impl EditorPreparedBlockCache` |
| `prune` | method | 2510–2525 | 16 | — | `impl EditorShapedLineCache` |
| `prune` | method | 2579–2594 | 16 | — | `impl EditorNumberShapeCache` |
| `prune_unreferenced_clean_documents` | method | 19101–19109 | 9 | — | `impl WorkspaceWindow` |
| `queue_active_caret_reveal_after_layout` | method | 8483–8503 | 21 | — | `impl WorkspaceWindow` |
| `queue_managed_mirror_flush` | method | 19956–19959 | 4 | — | `impl WorkspaceWindow` |
| `queue_read_aloud_window` | method | 5110–5122 | 13 | — | `impl WorkspaceWindow` |
| `queue_save` | method | 15555–15604 | 50 | — | `impl WorkspaceWindow` |
| `rail_button` | method | 27556–27609 | 54 | — | `impl WorkspaceWindow` |
| `rail_flat_files_button` | method | 22964–22979 | 16 | — | `impl WorkspaceWindow` |
| `rail_git_changes_button` | method | 22981–22996 | 16 | — | `impl WorkspaceWindow` |
| `rail_open_vault_button` | method | 22941–22962 | 22 | — | `impl WorkspaceWindow` |
| `rail_plugin_button` | method | 22998–23049 | 52 | — | `impl WorkspaceWindow` |
| `rail_plugin_overflow_button` | method | 23051–23097 | 47 | — | `impl WorkspaceWindow` |
| `rail_read_aloud_button` | method | 22574–22588 | 15 | — | `impl WorkspaceWindow` |
| `rail_search_button` | method | 22553–22572 | 20 | — | `impl WorkspaceWindow` |
| `rail_section_divider` | fn | 384–398 | 15 | — | — |
| `range_row_rects` | method | 2033–2115 | 83 | — | `impl EditorTextLayout` |
| `read_aloud_backend_from_settings` | method | 4150–4163 | 14 | — | `impl WorkspaceWindow` |
| `read_aloud_buffer_debug_line` | method | 4682–4750 | 69 | — | `impl WorkspaceWindow` |
| `read_aloud_buffer_state_color` | method | 4752–4761 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_elapsed_in_chunk` | method | 4400–4412 | 13 | — | `impl WorkspaceWindow` |
| `read_aloud_highlight_for_revision` | fn | 33762–33782 | 21 | — | — |
| `read_aloud_highlights` | method | 5705–5725 | 21 | — | `impl WorkspaceWindow` |
| `read_aloud_is_audible` | method | 4974–4987 | 14 | — | `impl WorkspaceWindow` |
| `read_aloud_offset_in_chunk` | fn | 34255–34271 | 17 | — | — |
| `read_aloud_position` | fn | 34273–34281 | 9 | — | — |
| `read_aloud_recording_debug_line` | method | 4804–4854 | 51 | — | `impl WorkspaceWindow` |
| `read_aloud_render_count` | method | 5474–5477 | 4 | — | `impl WorkspaceWindow` |
| `read_aloud_render_queue_lines` | method | 5479–5508 | 30 | — | `impl WorkspaceWindow` |
| `read_aloud_running_anchor` | method | 4414–4419 | 6 | — | `impl WorkspaceWindow` |
| `read_aloud_segment_state_color` | method | 4763–4772 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_session_active` | method | 4989–5006 | 18 | — | `impl WorkspaceWindow` |
| `read_aloud_status_label` | method | 4663–4680 | 18 | — | `impl WorkspaceWindow` |
| `read_aloud_targets_active_document` | method | 4956–4972 | 17 | — | `impl WorkspaceWindow` |
| `read_aloud_timeline_bucket_color` | method | 4774–4802 | 29 | — | `impl WorkspaceWindow` |
| `rebase_source_ranges_after_edit` | fn | 1135–1175 | 41 | — | — |
| `rebase_spellcheck_cache_after_edit` | method | 8401–8417 | 17 | — | `impl WorkspaceWindow` |
| `reconcile_manual_created_paths` | method | 16307–16333 | 27 | — | `impl WorkspaceWindow` |
| `record_editor_page_target` | method | 14252–14297 | 46 | — | `impl WorkspaceWindow` |
| `record_plugin_fault` | method | 6101–6110 | 10 | — | `impl WorkspaceWindow` |
| `refresh_external_quick_open_items` | method | 10847–10882 | 36 | — | `impl WorkspaceWindow` |
| `refresh_global_search_fast` | method | 11036–11078 | 43 | — | `impl WorkspaceWindow` |
| `refresh_read_aloud_after_document_change` | method | 5667–5703 | 37 | — | `impl WorkspaceWindow` |
| `refresh_spotlight_fast` | method | 10884–11034 | 151 | — | `impl WorkspaceWindow` |
| `reindex_vault_deltas` | method | 6915–7126 | 212 | — | `impl WorkspaceWindow` |
| `release_filter_fields` | method | 10102–10111 | 10 | — | `impl WorkspaceWindow` |
| `reload_disk` | method | 19004–19027 | 24 | — | `impl WorkspaceWindow` |
| `reload_document_preserving_view` | method | 6734–6782 | 49 | — | `impl WorkspaceWindow` |
| `reload_plugin_catalog` | method | 5872–5940 | 69 | — | `impl WorkspaceWindow` |
| `remove_external_entry_now` | method | 19839–19878 | 40 | — | `impl WorkspaceWindow` |
| `remove_vault_metadata_path_prefix` | method | 16186–16215 | 30 | — | `impl WorkspaceWindow` |
| `rename_cursor_for_position` | fn | 33286–33299 | 14 | — | — |
| `rename_finish_pointer_selection` | fn | 33418–33424 | 7 | — | — |
| `rename_finish_selection` | fn | 33408–33416 | 9 | — | — |
| `rename_lane_width` | fn | 34320–34334 | 15 | — | — |
| `rename_prepare_selection` | fn | 33400–33406 | 7 | — | — |
| `rename_scroll_offset` | fn | 34311–34318 | 8 | — | — |
| `rename_selection_range` | fn | 33394–33398 | 5 | — | — |
| `rename_target_relative_path` | fn | 34336–34350 | 15 | — | — |
| `rename_word_class` | fn | 33308–33316 | 9 | — | — |
| `rename_word_range` | fn | 33318–33356 | 39 | — | — |
| `render` | method | 2745–2757 | 13 | — | `impl Render for ControlTooltip` |
| `render` | method | 2792–2812 | 21 | — | `impl Render for TtsRenderQueueTooltip` |
| `render` | method | 32038–32801 | 764 | — | `impl Render for EditorSurface` |
| `render` | method | 32805–33042 | 238 | — | `impl Render for WorkspaceWindow` |
| `render_activity_rail` | method | 27510–27554 | 45 | — | `impl WorkspaceWindow` |
| `render_activity_rail_plugin_overflow` | method | 23099–23171 | 73 | — | `impl WorkspaceWindow` |
| `render_conflict_banner` | method | 26406–26463 | 58 | — | `impl WorkspaceWindow` |
| `render_context_menu` | method | 30334–31003 | 670 | — | `impl WorkspaceWindow` |
| `render_document_breadcrumbs` | method | 24033–24191 | 159 | — | `impl WorkspaceWindow` |
| `render_document_more_control` | method | 24532–24560 | 29 | — | `impl WorkspaceWindow` |
| `render_editor` | method | 25603–25685 | 83 | — | `impl WorkspaceWindow` |
| `render_editor_focus_control` | method | 24788–24811 | 24 | — | `impl WorkspaceWindow` |
| `render_editor_page_controls` | method | 24717–24736 | 20 | — | `impl WorkspaceWindow` |
| `render_external_close_prompt` | method | 31005–31151 | 147 | — | `impl WorkspaceWindow` |
| `render_file_tooltip_overlay` | method | 16796–16922 | 127 | — | `impl WorkspaceWindow` |
| `render_filter_field` | method | 21547–21734 | 188 | — | `impl WorkspaceWindow` |
| `render_find_field` | method | 25804–25931 | 128 | — | `impl WorkspaceWindow` |
| `render_find_in_file` | method | 25933–26404 | 472 | — | `impl WorkspaceWindow` |
| `render_flat_files` | method | 20593–21087 | 495 | — | `impl WorkspaceWindow` |
| `render_font_picker` | method | 28649–28789 | 141 | — | `impl WorkspaceWindow` |
| `render_git_changes_sidebar` | method | 21089–21338 | 250 | — | `impl WorkspaceWindow` |
| `render_git_history_popup` | method | 24813–25160 | 348 | — | `impl WorkspaceWindow` |
| `render_git_navigation_controls` | method | 24562–24627 | 66 | — | `impl WorkspaceWindow` |
| `render_git_rename_prompt` | method | 31153–31300 | 148 | — | `impl WorkspaceWindow` |
| `render_git_sidebar_callout` | method | 21340–21402 | 63 | — | `impl WorkspaceWindow` |
| `render_global_search` | method | 23595–24031 | 437 | — | `impl WorkspaceWindow` |
| `render_notice` | method | 31302–31321 | 20 | — | `impl WorkspaceWindow` |
| `render_outline_pane` | method | 22109–22225 | 117 | — | `impl WorkspaceWindow` |
| `render_plugin_command_picker` | method | 29614–29838 | 225 | — | `impl WorkspaceWindow` |
| `render_read_aloud_document_change_prompt` | method | 27208–27297 | 90 | — | `impl WorkspaceWindow` |
| `render_read_aloud_launch_panel` | method | 26465–27106 | 642 | — | `impl WorkspaceWindow` |
| `render_read_aloud_sidebar` | method | 22590–22939 | 350 | — | `impl WorkspaceWindow` |
| `render_right_pane` | method | 21903–21995 | 93 | — | `impl WorkspaceWindow` |
| `render_right_pane_body` | method | 22020–22034 | 15 | — | `impl WorkspaceWindow` |
| `render_right_pane_header` | method | 21997–22018 | 22 | — | `impl WorkspaceWindow` |
| `render_right_pane_switcher` | method | 22311–22331 | 21 | — | `impl WorkspaceWindow` |
| `render_scrollbar` | method | 17837–17909 | 73 | — | `impl WorkspaceWindow` |
| `render_search_correction_strip` | method | 23332–23417 | 86 | — | `impl WorkspaceWindow` |
| `render_search_stats_strip` | method | 23419–23455 | 37 | — | `impl WorkspaceWindow` |
| `render_settings_content` | method | 28881–29612 | 732 | — | `impl WorkspaceWindow` |
| `render_settings_overlay` | method | 30122–30263 | 142 | — | `impl WorkspaceWindow` |
| `render_sidebar` | method | 21736–21901 | 166 | — | `impl WorkspaceWindow` |
| `render_sidebar_filter` | method | 21531–21545 | 15 | — | `impl WorkspaceWindow` |
| `render_spell_suggestion_menu` | method | 30265–30332 | 68 | — | `impl WorkspaceWindow` |
| `render_spotlight` | method | 27793–28275 | 483 | — | `impl WorkspaceWindow` |
| `render_spotlight_content_row` | method | 27686–27781 | 96 | — | `impl WorkspaceWindow` |
| `render_spotlight_row` | method | 27611–27684 | 74 | — | `impl WorkspaceWindow` |
| `render_spotlight_section_header` | method | 27783–27791 | 9 | — | `impl WorkspaceWindow` |
| `render_status` | method | 27376–27508 | 133 | — | `impl WorkspaceWindow` |
| `render_tabbar` | method | 24306–24530 | 225 | — | `impl WorkspaceWindow` |
| `render_topbar` | method | 24193–24304 | 112 | — | `impl WorkspaceWindow` |
| `render_transform_preview` | method | 29840–30120 | 281 | — | `impl WorkspaceWindow` |
| `render_tree` | method | 20069–20591 | 523 | — | `impl WorkspaceWindow` |
| `render_tts_consent_overlay` | method | 27108–27206 | 99 | — | `impl WorkspaceWindow` |
| `render_vault_switcher` | method | 28361–28547 | 187 | — | `impl WorkspaceWindow` |
| `render_vault_switcher_search_field` | method | 28277–28359 | 83 | — | `impl WorkspaceWindow` |
| `reobserve_external_existence_if_stale` | method | 10766–10799 | 34 | — | `impl WorkspaceWindow` |
| `reorder_activity_rail_item` | method | 21503–21529 | 27 | — | `impl WorkspaceWindow` |
| `reordered_activity_rail_preference` | fn | 742–789 | 48 | — | — |
| `replace_active_find_match` | method | 12236–12266 | 31 | — | `impl WorkspaceWindow` |
| `replace_active_find_match_and_navigate` | method | 12268–12325 | 58 | — | `impl WorkspaceWindow` |
| `replace_all_find_matches` | method | 12334–12356 | 23 | — | `impl WorkspaceWindow` |
| `replace_and_mark_text_in_range` | method | 31612–31706 | 95 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_filter_text` | method | 10193–10205 | 13 | — | `impl WorkspaceWindow` |
| `replace_find_text` | method | 12599–12622 | 24 | — | `impl WorkspaceWindow` |
| `replace_rename_selection` | fn | 33436–33446 | 11 | — | — |
| `replace_search_input_text` | method | 10399–10450 | 52 | — | `impl WorkspaceWindow` |
| `replace_spelling` | method | 12033–12072 | 40 | — | `impl WorkspaceWindow` |
| `replace_text_in_range` | method | 31539–31610 | 72 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_vault_switcher_text` | method | 9696–9743 | 48 | — | `impl WorkspaceWindow` |
| `replacement_summary` | fn | 33061–33084 | 24 | — | — |
| `request_animated_editor_scroll` | method | 13733–13744 | 12 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_centred` | method | 13775–13783 | 9 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_to_offset` | method | 13746–13773 | 28 | — | `impl WorkspaceWindow` |
| `request_close_other_tabs` | method | 18629–18646 | 18 | — | `impl WorkspaceWindow` |
| `request_close_tab` | method | 18760–18809 | 50 | — | `impl WorkspaceWindow` |
| `request_close_tabs` | method | 18660–18698 | 39 | — | `impl WorkspaceWindow` |
| `request_close_tabs_to_the_right` | method | 18648–18658 | 11 | — | `impl WorkspaceWindow` |
| `request_context_menu_spelling` | method | 11890–11923 | 34 | — | `impl WorkspaceWindow` |
| `request_editor_scroll_tween` | method | 13785–13802 | 18 | — | `impl WorkspaceWindow` |
| `request_external_observation` | method | 6691–6707 | 17 | — | `impl WorkspaceWindow` |
| `request_flat_previews` | method | 19596–19685 | 90 | — | `impl WorkspaceWindow` |
| `request_git_commit` | method | 15290–15342 | 53 | — | `impl WorkspaceWindow` |
| `request_git_history` | method | 15368–15409 | 42 | — | `impl WorkspaceWindow` |
| `request_git_preview` | method | 15422–15471 | 50 | — | `impl WorkspaceWindow` |
| `request_outline_center` | method | 17069–17076 | 8 | — | `impl WorkspaceWindow` |
| `request_remove_external_entry` | method | 19880–19901 | 22 | — | `impl WorkspaceWindow` |
| `request_sidebar_reveal_for_active_file` | method | 19400–19420 | 21 | — | `impl WorkspaceWindow` |
| `request_spell_suggestions` | method | 11856–11888 | 33 | — | `impl WorkspaceWindow` |
| `request_vault_switch` | method | 15886–15977 | 92 | — | `impl WorkspaceWindow` |
| `reset_caret_blink` | method | 4064–4067 | 4 | — | `impl WorkspaceWindow` |
| `reset_git_view_for_navigation` | method | 14601–14619 | 19 | — | `impl WorkspaceWindow` |
| `reset_minimap_for_navigation` | method | 13277–13285 | 9 | — | `impl WorkspaceWindow` |
| `reset_read_aloud_clock` | method | 4431–4442 | 12 | — | `impl WorkspaceWindow` |
| `resolve_find_reveal_anchor` | method | 12738–12760 | 23 | — | `impl WorkspaceWindow` |
| `restore_active_view_state` | method | 7666–7714 | 49 | — | `impl WorkspaceWindow` |
| `restore_git_preview` | method | 15473–15530 | 58 | — | `impl WorkspaceWindow` |
| `restore_git_rename_edit` | method | 15246–15261 | 16 | — | `impl WorkspaceWindow` |
| `restore_pending_flat_scroll` | method | 19701–19713 | 13 | — | `impl WorkspaceWindow` |
| `restore_pending_tree_scroll` | method | 19687–19699 | 13 | — | `impl WorkspaceWindow` |
| `revalidate_active_document_on_activation` | method | 6709–6732 | 24 | — | `impl WorkspaceWindow` |
| `revalidate_loaded_documents_from_hints` | method | 6784–6818 | 35 | — | `impl WorkspaceWindow` |
| `reveal_active_caret` | method | 8623–8724 | 102 | — | `impl WorkspaceWindow` |
| `reveal_editor_source_offset` | method | 12895–12920 | 26 | — | `impl WorkspaceWindow` |
| `reveal_find_match` | method | 12829–12846 | 18 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 9548–9563 | 16 | — | `impl WorkspaceWindow` |
| `reveal_pending_flat_file` | method | 19563–19579 | 17 | — | `impl WorkspaceWindow` |
| `reveal_pending_tree_file` | method | 19541–19561 | 21 | — | `impl WorkspaceWindow` |
| `reveal_read_aloud_file` | method | 5080–5108 | 29 | — | `impl WorkspaceWindow` |
| `reveal_search_results_page_when_visible` | method | 23509–23536 | 28 | — | `impl WorkspaceWindow` |
| `reveal_selected_search_result` | method | 23555–23572 | 18 | — | `impl WorkspaceWindow` |
| `reveal_spoken_document` | method | 5047–5078 | 32 | — | `impl WorkspaceWindow` |
| `rewrite_vault_metadata_path_prefix` | method | 16146–16184 | 39 | — | `impl WorkspaceWindow` |
| `rewritten_relative_path` | fn | 34366–34377 | 12 | — | — |
| `right_pane_content` | method | 22036–22040 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_mode_button` | method | 22333–22361 | 29 | — | `impl WorkspaceWindow` |
| `right_pane_outline` | method | 22042–22088 | 47 | — | `impl WorkspaceWindow` |
| `right_pane_resize_owns_cursor` | method | 17104–17108 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_visible` | method | 17034–17043 | 10 | — | `impl WorkspaceWindow` |
| `run_plugin_command` | method | 5942–5990 | 49 | — | `impl WorkspaceWindow` |
| `sanitize_save_suggestion` | fn | 33448–33467 | 20 | — | — |
| `save_copy` | method | 19033–19065 | 33 | — | `impl WorkspaceWindow` |
| `scaled_ui_text_px` | fn | 33713–33715 | 3 | — | — |
| `schedule_decorations_write` | method | 19214–19223 | 10 | — | `impl WorkspaceWindow` |
| `schedule_git_status_refresh` | method | 14621–14626 | 6 | — | `impl WorkspaceWindow` |
| `schedule_session_write` | method | 19134–19141 | 8 | — | `impl WorkspaceWindow` |
| `scroll_editor_from_minimap_wheel` | method | 13884–13910 | 27 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 25402–25431 | 30 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 13550–13571 | 22 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line` | method | 13530–13548 | 19 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line_centred` | method | 13573–13601 | 29 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_top` | method | 25310–25378 | 69 | — | `impl WorkspaceWindow` |
| `scroll_to_active_find_match` | method | 12854–12893 | 40 | — | `impl WorkspaceWindow` |
| `scrollbar_metrics` | method | 17424–17569 | 146 | — | `impl WorkspaceWindow` |
| `scrollbar_progress_from_units` | fn | 33887–33893 | 7 | — | — |
| `scrollbar_track_progress` | method | 14364–14377 | 14 | — | `impl WorkspaceWindow` |
| `search_accepts_platform_input` | method | 9841–9843 | 3 | — | `impl WorkspaceWindow` |
| `search_as_typed` | method | 10646–10659 | 14 | — | `impl WorkspaceWindow` |
| `search_captures_keyboard` | method | 9845–9854 | 10 | — | `impl WorkspaceWindow` |
| `search_input_adjacent_caret_utf16` | method | 10307–10324 | 18 | — | `impl WorkspaceWindow` |
| `search_input_caret_utf16` | method | 9864–9876 | 13 | — | `impl WorkspaceWindow` |
| `search_input_selected_text` | method | 18371–18379 | 9 | — | `impl WorkspaceWindow` |
| `search_input_utf16_for_point` | method | 9887–9910 | 24 | — | `impl WorkspaceWindow` |
| `search_input_word_utf16` | method | 9955–9962 | 8 | — | `impl WorkspaceWindow` |
| `search_options_changed` | method | 10677–10693 | 17 | — | `impl WorkspaceWindow` |
| `search_query_mutated` | method | 10369–10385 | 17 | — | `impl WorkspaceWindow` |
| `search_result_tooltip_key` | fn | 683–689 | 7 | — | — |
| `seek_read_aloud_to` | method | 5600–5620 | 21 | — | `impl WorkspaceWindow` |
| `select_all_editor` | method | 18466–18481 | 16 | — | `impl WorkspaceWindow` |
| `select_all_filter` | method | 10302–10305 | 4 | — | `impl WorkspaceWindow` |
| `select_all_find` | method | 12581–12588 | 8 | — | `impl WorkspaceWindow` |
| `select_all_rename` | method | 9019–9026 | 8 | — | `impl WorkspaceWindow` |
| `select_all_search_input` | method | 18405–18411 | 7 | — | `impl WorkspaceWindow` |
| `select_all_vault_switcher` | method | 18363–18369 | 7 | — | `impl WorkspaceWindow` |
| `select_read_aloud_provider` | method | 4165–4185 | 21 | — | `impl WorkspaceWindow` |
| `selected_character_count` | fn | 34240–34253 | 14 | — | — |
| `selected_text_range` | method | 31408–31473 | 66 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `selection_highlight_halves` | fn | 868–902 | 35 | — | — |
| `set_editor_font_size` | method | 13108–13123 | 16 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 12624–12637 | 14 | — | `impl WorkspaceWindow` |
| `set_font_family` | method | 28578–28593 | 16 | — | `impl WorkspaceWindow` |
| `set_git_change_staged` | method | 14698–14722 | 25 | — | `impl WorkspaceWindow` |
| `set_read_aloud_follow` | method | 4310–4333 | 24 | — | `impl WorkspaceWindow` |
| `set_right_pane_mode` | method | 17078–17092 | 15 | — | `impl WorkspaceWindow` |
| `set_right_pane_visible` | method | 17049–17067 | 19 | — | `impl WorkspaceWindow` |
| `set_search_input_selection` | method | 9878–9885 | 8 | — | `impl WorkspaceWindow` |
| `set_sidebar_sort` | method | 16591–16623 | 33 | — | `impl WorkspaceWindow` |
| `set_sidebar_visible` | method | 16519–16527 | 9 | — | `impl WorkspaceWindow` |
| `set_tab_color` | method | 18718–18738 | 21 | — | `impl WorkspaceWindow` |
| `set_tree_label` | method | 19289–19302 | 14 | — | `impl WorkspaceWindow` |
| `set_vault_switcher_selection` | method | 9687–9694 | 8 | — | `impl WorkspaceWindow` |
| `settings` | mod | 1678–1678 | 1 | — | — |
| `settings::SettingsWindow` | use | 1679–1679 | 1 | pub | `settings` |
| `settings_button` | method | 28791–28815 | 25 | — | `impl WorkspaceWindow` |
| `settings_font_button` | method | 28607–28647 | 41 | — | `impl WorkspaceWindow` |
| `settings_nav_item` | method | 28817–28845 | 29 | — | `impl WorkspaceWindow` |
| `settings_row` | method | 28847–28879 | 33 | — | `impl WorkspaceWindow` |
| `settle_editor_page_history` | method | 14311–14328 | 18 | — | `impl WorkspaceWindow` |
| `shape_editor_number` | fn | 32005–32029 | 25 | — | — |
| `shape_editor_static_line` | fn | 31986–32003 | 18 | — | — |
| `shaped_single_line_width` | fn | 1191–1214 | 24 | — | — |
| `show_file_tree` | method | 16529–16544 | 16 | — | `impl WorkspaceWindow` |
| `show_find_event` | method | 4111–4125 | 15 | — | `impl WorkspaceWindow` |
| `show_flat_files` | method | 16546–16552 | 7 | — | `impl WorkspaceWindow` |
| `show_git_changes` | method | 16580–16589 | 10 | — | `impl WorkspaceWindow` |
| `show_notice` | method | 4069–4074 | 6 | — | `impl WorkspaceWindow` |
| `show_read_only_edit_notice` | method | 13229–13245 | 17 | — | `impl WorkspaceWindow` |
| `sidebar_filter_folded` | method | 10032–10042 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_follow_button` | method | 22404–22432 | 29 | — | `impl WorkspaceWindow` |
| `sidebar_resize_owns_cursor` | method | 16999–17009 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_settings_button` | method | 22529–22551 | 23 | — | `impl WorkspaceWindow` |
| `source` | method | 1792–1799 | 8 | — | `impl FileOperationKind` |
| `source_offset_for_pointer` | fn | 33243–33273 | 31 | — | — |
| `source_offset_for_pointer_row` | fn | 33144–33165 | 22 | — | — |
| `spawn_create` | method | 18875–18879 | 5 | — | `impl WorkspaceWindow` |
| `spawn_create_with_parent` | method | 18891–18968 | 78 | — | `impl WorkspaceWindow` |
| `spawn_external_export` | method | 18008–18011 | 4 | — | `impl WorkspaceWindow` |
| `spawn_external_export_target` | method | 17966–18006 | 41 | — | `impl WorkspaceWindow` |
| `spawn_external_reconcile` | method | 19785–19799 | 15 | — | `impl WorkspaceWindow` |
| `spawn_file_operation` | method | 9318–9431 | 114 | — | `impl WorkspaceWindow` |
| `spawn_import_external_paths` | method | 4534–4582 | 49 | — | `impl WorkspaceWindow` |
| `spawn_open_note` | method | 7486–7489 | 4 | — | `impl WorkspaceWindow` |
| `spawn_workspace_switch` | method | 16007–16081 | 75 | — | `impl WorkspaceWindow` |
| `spell_suggestion_request_at` | method | 11814–11854 | 41 | — | `impl WorkspaceWindow` |
| `spelling_block_height` | fn | 33108–33125 | 18 | — | — |
| `split_activity_rail_plugins` | fn | 365–382 | 18 | — | — |
| `spoken_row_extent` | method | 1979–2031 | 53 | — | `impl EditorTextLayout` |
| `spotlight_highlight_terms` | fn | 713–721 | 9 | — | — |
| `spotlight_title_text` | fn | 691–711 | 21 | — | — |
| `stable_block_height` | fn | 33936–33957 | 22 | — | — |
| `stable_block_span` | fn | 33927–33934 | 8 | — | — |
| `stable_fraction_within_block` | fn | 33959–33969 | 11 | — | — |
| `stable_offset_within_block` | fn | 33971–34000 | 30 | — | — |
| `start_initial_index` | fn | 34093–34213 | 121 | — | — |
| `start_next_read_aloud_render` | method | 5449–5458 | 10 | — | `impl WorkspaceWindow` |
| `start_pending_editor_scroll_tween` | method | 13804–13882 | 79 | — | `impl WorkspaceWindow` |
| `start_read_aloud_from_ui` | method | 4298–4308 | 11 | — | `impl WorkspaceWindow` |
| `start_read_aloud_plan` | method | 4856–4873 | 18 | — | `impl WorkspaceWindow` |
| `start_read_aloud_render_job` | method | 5442–5447 | 6 | — | `impl WorkspaceWindow` |
| `start_watcher_service` | fn | 34029–34091 | 63 | — | — |
| `starts_a_wrapped_row` | method | 1939–1960 | 22 | — | `impl EditorTextLayout` |
| `status_bar_inset` | method | 27299–27313 | 15 | — | `impl WorkspaceWindow` |
| `status_read_aloud_button` | method | 27315–27374 | 60 | — | `impl WorkspaceWindow` |
| `status_right_pane_toggle` | method | 22363–22402 | 40 | — | `impl WorkspaceWindow` |
| `status_sidebar_toggle` | method | 23294–23330 | 37 | — | `impl WorkspaceWindow` |
| `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet…` | use | 142–151 | 10 | — | `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, VecDeque}, ops::Range, path::PathBuf, rc::Rc, sync::Arc, thread, time` |
| `step_editor_font_size` | method | 13098–13106 | 9 | — | `impl WorkspaceWindow` |
| `step_git_history_preview` | method | 13247–13275 | 29 | — | `impl WorkspaceWindow` |
| `stop_editor_drag_autoscroll` | method | 8034–8036 | 3 | — | `impl WorkspaceWindow` |
| `stop_read_aloud` | method | 5658–5665 | 8 | — | `impl WorkspaceWindow` |
| `stop_read_aloud_after_document_change` | method | 5746–5749 | 4 | — | `impl WorkspaceWindow` |
| `sync_editor_focus_mode_panels` | method | 24650–24675 | 26 | — | `impl WorkspaceWindow` |
| `sync_editor_list` | method | 25192–25308 | 117 | — | `impl WorkspaceWindow` |
| `sync_editor_top_anchor` | method | 13713–13718 | 6 | — | `impl WorkspaceWindow` |
| `sync_flat_list_rows` | method | 19339–19371 | 33 | — | `impl WorkspaceWindow` |
| `sync_media_session` | method | 5258–5315 | 58 | — | `impl WorkspaceWindow` |
| `sync_outline_list_rows` | method | 22227–22270 | 44 | — | `impl WorkspaceWindow` |
| `sync_reveal_to_active_cursor` | method | 8464–8481 | 18 | — | `impl WorkspaceWindow` |
| `sync_search_results_list` | method | 23538–23553 | 16 | — | `impl WorkspaceWindow` |
| `sync_session_model` | method | 19111–19132 | 22 | — | `impl WorkspaceWindow` |
| `sync_tree_list_rows` | method | 19304–19337 | 34 | — | `impl WorkspaceWindow` |
| `tab_ground` | fn | 827–853 | 27 | — | — |
| `tab_label_color_name` | fn | 855–866 | 12 | — | — |
| `table_layout` | mod | 32031–32031 | 1 | — | — |
| `table_layout::*` | use | 32032–32032 | 1 | — | `table_layout` |
| `tests` | mod | 34385–34386 | 2 | — | — |
| `text` | method | 2225–2233 | 9 | — | `impl PendingEditorBlockLayout` |
| `text_for_range` | method | 31356–31406 | 51 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `tick` | method | 3743–4062 | 320 | — | `impl WorkspaceWindow` |
| `tick_editor_drag_autoscroll` | method | 7998–8032 | 35 | — | `impl WorkspaceWindow` |
| `title` | method | 1619–1630 | 12 | — | `impl SettingsSection` |
| `title` | method | 1668–1675 | 8 | — | `impl FontSettingTarget` |
| `toggle_editor_focus_mode` | method | 24677–24715 | 39 | — | `impl WorkspaceWindow` |
| `toggle_editor_width_mode` | method | 13187–13200 | 14 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 12848–12852 | 5 | — | `impl WorkspaceWindow` |
| `toggle_find_replace_row` | method | 12144–12150 | 7 | — | `impl WorkspaceWindow` |
| `toggle_git_history` | method | 15411–15420 | 10 | — | `impl WorkspaceWindow` |
| `toggle_loose_search` | method | 10695–10700 | 6 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud` | method | 5317–5394 | 78 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud_panel` | method | 4591–4595 | 5 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud_recording` | method | 5510–5567 | 58 | — | `impl WorkspaceWindow` |
| `toggle_read_only_mode` | method | 13164–13185 | 22 | — | `impl WorkspaceWindow` |
| `toggle_reading_mode` | method | 13125–13144 | 20 | — | `impl WorkspaceWindow` |
| `toggle_regex_search` | method | 10702–10705 | 4 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 17045–17047 | 3 | — | `impl WorkspaceWindow` |
| `toggle_search_case` | method | 10707–10710 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_whole_word` | method | 10712–10715 | 4 | — | `impl WorkspaceWindow` |
| `toggle_show_markdown_source` | method | 13146–13162 | 17 | — | `impl WorkspaceWindow` |
| `toggle_sidebar` | method | 16625–16627 | 3 | — | `impl WorkspaceWindow` |
| `toggle_sidebar_follow_active` | method | 19518–19539 | 22 | — | `impl WorkspaceWindow` |
| `toggle_tab_lock` | method | 18700–18716 | 17 | — | `impl WorkspaceWindow` |
| `toggle_task_checkbox_at` | method | 7804–7835 | 32 | — | `impl WorkspaceWindow` |
| `toggle_tree_folder` | method | 7748–7761 | 14 | — | `impl WorkspaceWindow` |
| `toggle_vault_switcher` | method | 16642–16658 | 17 | — | `impl WorkspaceWindow` |
| `top_vault_selector` | method | 23233–23292 | 60 | — | `impl WorkspaceWindow` |
| `trailing_ellipsis_to_width` | fn | 1250–1295 | 46 | — | — |
| `tree_label_color` | fn | 805–815 | 11 | — | — |
| `tree_projection_cache_matches` | fn | 2723–2738 | 16 | — | — |
| `tree_sort_button` | method | 22434–22463 | 30 | — | `impl WorkspaceWindow` |
| `typography_generation` | method | 2652–2672 | 21 | — | `impl EditorSurface` |
| `ui_px` | fn | 33722–33729 | 8 | — | — |
| `ui_text_px` | fn | 33717–33720 | 4 | — | — |
| `ui_text_scale` | fn | 33702–33711 | 10 | — | — |
| `unix_now_ms` | fn | 904–910 | 7 | — | — |
| `unmark_text` | method | 31514–31537 | 24 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `update_activity_rail_drag` | method | 21457–21473 | 17 | — | `impl WorkspaceWindow` |
| `update_editor_drag_autoscroll` | method | 7957–7996 | 40 | — | `impl WorkspaceWindow` |
| `update_filter_drag` | method | 10156–10178 | 23 | — | `impl WorkspaceWindow` |
| `update_find_field_drag` | method | 25778–25802 | 25 | — | `impl WorkspaceWindow` |
| `update_minimap_drag` | method | 14463–14507 | 45 | — | `impl WorkspaceWindow` |
| `update_read_aloud_offset` | method | 4491–4503 | 13 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 17110–17124 | 15 | — | `impl WorkspaceWindow` |
| `update_scrollbar_drag` | method | 17793–17822 | 30 | — | `impl WorkspaceWindow` |
| `update_search_input_drag` | method | 9964–9984 | 21 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 17011–17023 | 13 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 16349–16365 | 17 | — | `impl WorkspaceWindow` |
| `utf8_offset_for_utf16_in_str` | fn | 33681–33700 | 20 | pub(crate) | — |
| `vault_display_name` | method | 5207–5216 | 10 | — | `impl WorkspaceWindow` |
| `vault_switcher_accepts_platform_input` | method | 9661–9663 | 3 | — | `impl WorkspaceWindow` |
| `vault_switcher_caret_utf16` | method | 9673–9685 | 13 | — | `impl WorkspaceWindow` |
| `vault_switcher_selected_text` | method | 18322–18331 | 10 | — | `impl WorkspaceWindow` |
| `vertical_scrollbar_geometry` | fn | 34011–34027 | 17 | — | — |
| `watcher_echo_matches_known_rename` | fn | 34352–34364 | 13 | — | — |
| `word_range_utf16` | fn | 33358–33372 | 15 | pub(crate) | — |
| `wrap_aware_visible_units` | fn | 33867–33885 | 19 | — | — |
| `wrapped_row_index` | fn | 1836–1846 | 11 | — | — |
| `zoom_shortcut_targets_editor` | method | 13066–13096 | 31 | — | `impl WorkspaceWindow` |

</details>

<a id="f8-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/mod.rs` -o `crates/app/src/ui/window/mod.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f9"></a>

## File 10 — `crates/app/src/ui/window/settings.rs`

<a id="f9-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 2404 |
| Bytes | 109836 (107.3 KiB) |
| Top-level items | 11 |
| Items (nested included) | 50 |
| Functions & methods | 40 |
| Free functions | 1 — 1 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 1 |
| Types | 1 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 1 / 43 (2.3%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl SettingsWindow` — 2227 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl SettingsWindow` | impl | 87–2313 | 2227 | 92.6% | 38 items |
| `impl Render for SettingsWindow` | trait impl | 2315–2404 | 90 | 3.7% | 1 items |
| `SettingsWindow` | struct | 10–30 | 21 | 0.9% | 16 members |

<a id="f9-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 1 | 54 | 2.2% |
| method | 39 | 2276 | 94.7% |
| struct | 1 | 21 | 0.9% |
| impl | 1 | 2227 | 92.6% |
| trait impl | 1 | 90 | 3.7% |
| use | 1 | 1 | 0.0% |
| module attr | 6 | 6 | 0.2% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 40 — `&self` 9, `&mut self` 25, `self` 0, no receiver 6, `async` 0
- **Visibility**: 3 `pub`, 0 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 47 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 1 / 43 (2.3%) of documentable items

<a id="f9-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! The settings window — its own OS window, its own navigation… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Split out of `window.rs` in iteration 68. The code is moved… 
     4–4            1  module attr   —            //! helpers it already used when it lived in the parent module,… 
     5–5            1  module attr   —            //! `SettingsSection` / `FontSettingTarget` enums, which the wo… 
     6–6            1  module attr   —            //! uses and which therefore stay in `mod.rs`.                   
     8–8            1  use           —            super::*                                                         
    10–30          21  struct        pub          SettingsWindow                                                   
    32–85          54  fn            —            validate_tts_manifest_exports                                    
    87–2313      2227  impl          —            impl SettingsWindow                                              → [impl](#f9-at-87)
  2315–2404        90  trait impl    —            impl Render for SettingsWindow                                   → [impl](#f9-at-2315)
```

<a id="f9-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsWindow`](#f9-at-87) | impl | 87–2313 | 2227 | 92.6% | 38 | 38 |
| [`impl Render for SettingsWindow`](#f9-at-2315) | trait impl | 2315–2404 | 90 | 3.7% | 1 | 1 |

<a id="f9-at-87"></a>

#### `impl SettingsWindow` — lines 87–2313 · 2227 lines · 38 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 88–154 | 67 | pub | — | 2 | 6 | `new` | 1 await |
| 156–207 | 52 | — | &mut self | 2 | 6 | `apply_to_workspace` | — |
| 209–213 | 5 | — | &mut self | 1 | 1 | `begin_theme_preview` | — |
| 215–228 | 14 | — | &mut self | 0 | 0 | `preview_theme_mode` | — |
| 230–246 | 17 | — | &mut self | 2 | 1 | `preview_theme_variant` | — |
| 248–254 | 7 | — | &mut self | 0 | 0 | `preview_default_theme` | — |
| 256–280 | 25 | — | &mut self | 3 | 5 | `commit_theme_preview` | — |
| 282–290 | 9 | pub | &mut self | 0 | 1 | `cancel_theme_preview` | — |
| 292–315 | 24 | — | &mut self | 2 | 6 | `reload_themes` | 1 await |
| 317–368 | 52 | — | &mut self | 4 | 8 | `install_local_theme` | 2 await |
| 370–381 | 12 | — | — | 0 | 2 | `publish_plugin_catalog` | — |
| 383–398 | 16 | — | &self | 0 | 4 | `run_plugin_command_from_settings` | — |
| 400–440 | 41 | — | &mut self | 1 | 4 | `configure_read_aloud_from_settings` | — |
| 442–468 | 27 | — | &mut self | 0 | 5 | `clear_read_aloud_consent_for_plugin` | — |
| 470–510 | 41 | — | &mut self | 4 | 5 | `set_plugin_secret_from_clipboard` | 1 await |
| 512–540 | 29 | — | &mut self | 3 | 5 | `clear_plugin_secret` | 1 await |
| 542–594 | 53 | — | &mut self | 3 | 5 | `install_local_plugin` | 2 await |
| 596–666 | 71 | — | &mut self | 6 | 10 | `set_plugin_enabled` | 1 await |
| 668–698 | 31 | — | &mut self | 3 | 5 | `uninstall_plugin` | 1 await |
| 700–731 | 32 | — | &mut self | 10 | 2 | `cycle_font` | — |
| 733–749 | 17 | — | &mut self | 4 | 2 | `adjust_font` | — |
| 751–758 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 760–775 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 777–784 | 8 | — | — | 4 | 1 | `default_font_family` | — |
| 786–788 | 3 | — | &mut self | 0 | 0 | `reset_font_family` | — |
| 790–799 | 10 | — | &mut self | 4 | 1 | `reset_font_size` | — |
| 801–810 | 10 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 812–831 | 20 | — | &mut self | 2 | 5 | `remember_section` | — |
| 833–976 | 144 | — | &mut self | 3 | 6 | `render_standalone_font_picker` | — |
| 978–1003 | 26 | — | — | 0 | 1 | `control_button` | — |
| 1005–1038 | 34 | — | — | 0 | 0 | `setting_row` | — |
| 1040–1066 | 27 | — | &self | 2 | 2 | `nav_item` | — |
| 1068–1120 | 53 | — | &self | 0 | 2 | `font_control` | — |
| 1122–1158 | 37 | — | &self | 0 | 1 | `font_size_control` | — |
| 1160–1185 | 26 | — | &self | 3 | 2 | `theme_mode_button` | — |
| 1187–1276 | 90 | — | &self | 10 | 2 | `theme_variant_card` | — |
| 1278–1433 | 156 | — | &self | 7 | 2 | `theme_controls` | — |
| 1435–2312 | 878 | — | &self | 37 | 10 | `section_content` | — |

<a id="f9-at-2315"></a>

#### `impl Render for SettingsWindow` — lines 2315–2404 · 90 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2316–2403 | 88 | — | &mut self | 0 | 2 | `render` | — |

<a id="f9-traits"></a>

### Traits

_No trait definitions._

<a id="f9-fns"></a>

### Free functions

1 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 32–85 | 54 | — | 3 | 2 | `validate_tts_manifest_exports` | — |

<a id="f9-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 10–30 | 21 | pub | struct | `SettingsWindow` | 16 | — | Standalone settings root. Settings keep their own presentation state, while every mutatio… |

<a id="f9-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `SettingsWindow` struct | field | `settings` | `AppSettings` | 14 | — | — |
| `SettingsWindow` struct | field | `section` | `SettingsSection` | 15 | — | — |
| `SettingsWindow` struct | field | `tree_sort` | `TreeSortMode` | 16 | — | — |
| `SettingsWindow` struct | field | `available_fonts` | `Vec<String>` | 17 | — | — |
| `SettingsWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 18 | — | — |
| `SettingsWindow` struct | field | `font_picker_list` | `ListState` | 19 | — | — |
| `SettingsWindow` struct | field | `font_catalog_loading` | `bool` | 20 | — | — |
| `SettingsWindow` struct | field | `target_workspace` | `AnyWindowHandle` | 21 | — | — |
| `SettingsWindow` struct | field | `plugin_store` | `PluginStore` | 22 | — | — |
| `SettingsWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 23 | — | — |
| `SettingsWindow` struct | field | `plugin_operation_in_flight` | `bool` | 24 | — | — |
| `SettingsWindow` struct | field | `plugin_status` | `Option<String>` | 25 | — | — |
| `SettingsWindow` struct | field | `theme_preview_original` | `Option<ThemeSelection>` | 26 | — | — |
| `SettingsWindow` struct | field | `theme_operation_in_flight` | `bool` | 27 | — | — |
| `SettingsWindow` struct | field | `theme_status` | `Option<String>` | 28 | — | — |
| `SettingsWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 29 | — | — |

<a id="f9-mods"></a>

### Modules

_No modules._

<a id="f9-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f9-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f9-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1435–2312 | 878 | — | &self | 37 | 10 | `section_content` | `impl SettingsWindow` |
| 1278–1433 | 156 | — | &self | 7 | 2 | `theme_controls` | `impl SettingsWindow` |
| 833–976 | 144 | — | &mut self | 3 | 6 | `render_standalone_font_picker` | `impl SettingsWindow` |
| 1187–1276 | 90 | — | &self | 10 | 2 | `theme_variant_card` | `impl SettingsWindow` |
| 2316–2403 | 88 | — | &mut self | 0 | 2 | `render` | `impl Render for SettingsWindow` |
| 596–666 | 71 | — | &mut self | 6 | 10 | `set_plugin_enabled` | `impl SettingsWindow` |
| 88–154 | 67 | pub | — | 2 | 6 | `new` | `impl SettingsWindow` |
| 32–85 | 54 | — | — | 3 | 2 | `validate_tts_manifest_exports` | — |
| 542–594 | 53 | — | &mut self | 3 | 5 | `install_local_plugin` | `impl SettingsWindow` |
| 1068–1120 | 53 | — | &self | 0 | 2 | `font_control` | `impl SettingsWindow` |
| 156–207 | 52 | — | &mut self | 2 | 6 | `apply_to_workspace` | `impl SettingsWindow` |
| 317–368 | 52 | — | &mut self | 4 | 8 | `install_local_theme` | `impl SettingsWindow` |
| 400–440 | 41 | — | &mut self | 1 | 4 | `configure_read_aloud_from_settings` | `impl SettingsWindow` |
| 470–510 | 41 | — | &mut self | 4 | 5 | `set_plugin_secret_from_clipboard` | `impl SettingsWindow` |
| 1122–1158 | 37 | — | &self | 0 | 1 | `font_size_control` | `impl SettingsWindow` |
| 1005–1038 | 34 | — | — | 0 | 0 | `setting_row` | `impl SettingsWindow` |
| 700–731 | 32 | — | &mut self | 10 | 2 | `cycle_font` | `impl SettingsWindow` |
| 668–698 | 31 | — | &mut self | 3 | 5 | `uninstall_plugin` | `impl SettingsWindow` |
| 512–540 | 29 | — | &mut self | 3 | 5 | `clear_plugin_secret` | `impl SettingsWindow` |
| 442–468 | 27 | — | &mut self | 0 | 5 | `clear_read_aloud_consent_for_plugin` | `impl SettingsWindow` |
| 1040–1066 | 27 | — | &self | 2 | 2 | `nav_item` | `impl SettingsWindow` |
| 978–1003 | 26 | — | — | 0 | 1 | `control_button` | `impl SettingsWindow` |
| 1160–1185 | 26 | — | &self | 3 | 2 | `theme_mode_button` | `impl SettingsWindow` |
| 256–280 | 25 | — | &mut self | 3 | 5 | `commit_theme_preview` | `impl SettingsWindow` |
| 292–315 | 24 | — | &mut self | 2 | 6 | `reload_themes` | `impl SettingsWindow` |
| 812–831 | 20 | — | &mut self | 2 | 5 | `remember_section` | `impl SettingsWindow` |
| 230–246 | 17 | — | &mut self | 2 | 1 | `preview_theme_variant` | `impl SettingsWindow` |
| 733–749 | 17 | — | &mut self | 4 | 2 | `adjust_font` | `impl SettingsWindow` |
| 383–398 | 16 | — | &self | 0 | 4 | `run_plugin_command_from_settings` | `impl SettingsWindow` |
| 760–775 | 16 | — | &mut self | 4 | 1 | `set_font_family` | `impl SettingsWindow` |
| 215–228 | 14 | — | &mut self | 0 | 0 | `preview_theme_mode` | `impl SettingsWindow` |
| 370–381 | 12 | — | — | 0 | 2 | `publish_plugin_catalog` | `impl SettingsWindow` |
| 790–799 | 10 | — | &mut self | 4 | 1 | `reset_font_size` | `impl SettingsWindow` |
| 801–810 | 10 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | `impl SettingsWindow` |
| 282–290 | 9 | pub | &mut self | 0 | 1 | `cancel_theme_preview` | `impl SettingsWindow` |
| 751–758 | 8 | — | &self | 4 | 1 | `font_family_for_target` | `impl SettingsWindow` |
| 777–784 | 8 | — | — | 4 | 1 | `default_font_family` | `impl SettingsWindow` |
| 248–254 | 7 | — | &mut self | 0 | 0 | `preview_default_theme` | `impl SettingsWindow` |
| 209–213 | 5 | — | &mut self | 1 | 1 | `begin_theme_preview` | `impl SettingsWindow` |
| 786–788 | 3 | — | &mut self | 0 | 0 | `reset_font_family` | `impl SettingsWindow` |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 1435–2312 | 878 | 10 | 37 | `section_content` | `impl SettingsWindow` |
| 596–666 | 71 | 10 | 6 | `set_plugin_enabled` | `impl SettingsWindow` |
| 317–368 | 52 | 8 | 4 | `install_local_theme` | `impl SettingsWindow` |
| 833–976 | 144 | 6 | 3 | `render_standalone_font_picker` | `impl SettingsWindow` |
| 88–154 | 67 | 6 | 2 | `new` | `impl SettingsWindow` |
| 156–207 | 52 | 6 | 2 | `apply_to_workspace` | `impl SettingsWindow` |
| 292–315 | 24 | 6 | 2 | `reload_themes` | `impl SettingsWindow` |
| 542–594 | 53 | 5 | 3 | `install_local_plugin` | `impl SettingsWindow` |
| 470–510 | 41 | 5 | 4 | `set_plugin_secret_from_clipboard` | `impl SettingsWindow` |
| 668–698 | 31 | 5 | 3 | `uninstall_plugin` | `impl SettingsWindow` |
| 512–540 | 29 | 5 | 3 | `clear_plugin_secret` | `impl SettingsWindow` |
| 442–468 | 27 | 5 | 0 | `clear_read_aloud_consent_for_plugin` | `impl SettingsWindow` |
| 256–280 | 25 | 5 | 3 | `commit_theme_preview` | `impl SettingsWindow` |
| 812–831 | 20 | 5 | 2 | `remember_section` | `impl SettingsWindow` |
| 400–440 | 41 | 4 | 1 | `configure_read_aloud_from_settings` | `impl SettingsWindow` |
| 383–398 | 16 | 4 | 0 | `run_plugin_command_from_settings` | `impl SettingsWindow` |
| 1278–1433 | 156 | 2 | 7 | `theme_controls` | `impl SettingsWindow` |
| 1187–1276 | 90 | 2 | 10 | `theme_variant_card` | `impl SettingsWindow` |
| 2316–2403 | 88 | 2 | 0 | `render` | `impl Render for SettingsWindow` |
| 32–85 | 54 | 2 | 3 | `validate_tts_manifest_exports` | — |
| 1068–1120 | 53 | 2 | 0 | `font_control` | `impl SettingsWindow` |
| 700–731 | 32 | 2 | 10 | `cycle_font` | `impl SettingsWindow` |
| 1040–1066 | 27 | 2 | 2 | `nav_item` | `impl SettingsWindow` |
| 1160–1185 | 26 | 2 | 3 | `theme_mode_button` | `impl SettingsWindow` |
| 733–749 | 17 | 2 | 4 | `adjust_font` | `impl SettingsWindow` |
| 370–381 | 12 | 2 | 0 | `publish_plugin_catalog` | `impl SettingsWindow` |
| 801–810 | 10 | 2 | 1 | `apply_editor_font_preset` | `impl SettingsWindow` |
| 1122–1158 | 37 | 1 | 0 | `font_size_control` | `impl SettingsWindow` |
| 978–1003 | 26 | 1 | 0 | `control_button` | `impl SettingsWindow` |
| 230–246 | 17 | 1 | 2 | `preview_theme_variant` | `impl SettingsWindow` |
| 760–775 | 16 | 1 | 4 | `set_font_family` | `impl SettingsWindow` |
| 790–799 | 10 | 1 | 4 | `reset_font_size` | `impl SettingsWindow` |
| 282–290 | 9 | 1 | 0 | `cancel_theme_preview` | `impl SettingsWindow` |
| 751–758 | 8 | 1 | 4 | `font_family_for_target` | `impl SettingsWindow` |
| 777–784 | 8 | 1 | 4 | `default_font_family` | `impl SettingsWindow` |
| 209–213 | 5 | 1 | 1 | `begin_theme_preview` | `impl SettingsWindow` |
| 1005–1038 | 34 | 0 | 0 | `setting_row` | `impl SettingsWindow` |
| 215–228 | 14 | 0 | 0 | `preview_theme_mode` | `impl SettingsWindow` |
| 248–254 | 7 | 0 | 0 | `preview_default_theme` | `impl SettingsWindow` |
| 786–788 | 3 | 0 | 0 | `reset_font_family` | `impl SettingsWindow` |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 1435–2312 | 878 | 37 | 38 | 10 | `section_content` | `impl SettingsWindow` |
| 1187–1276 | 90 | 10 | 11 | 2 | `theme_variant_card` | `impl SettingsWindow` |
| 700–731 | 32 | 10 | 11 | 2 | `cycle_font` | `impl SettingsWindow` |
| 1278–1433 | 156 | 7 | 8 | 2 | `theme_controls` | `impl SettingsWindow` |
| 596–666 | 71 | 6 | 7 | 10 | `set_plugin_enabled` | `impl SettingsWindow` |
| 317–368 | 52 | 4 | 5 | 8 | `install_local_theme` | `impl SettingsWindow` |
| 470–510 | 41 | 4 | 5 | 5 | `set_plugin_secret_from_clipboard` | `impl SettingsWindow` |
| 733–749 | 17 | 4 | 5 | 2 | `adjust_font` | `impl SettingsWindow` |
| 760–775 | 16 | 4 | 5 | 1 | `set_font_family` | `impl SettingsWindow` |
| 790–799 | 10 | 4 | 5 | 1 | `reset_font_size` | `impl SettingsWindow` |
| 751–758 | 8 | 4 | 5 | 1 | `font_family_for_target` | `impl SettingsWindow` |
| 777–784 | 8 | 4 | 5 | 1 | `default_font_family` | `impl SettingsWindow` |
| 833–976 | 144 | 3 | 4 | 6 | `render_standalone_font_picker` | `impl SettingsWindow` |
| 32–85 | 54 | 3 | 4 | 2 | `validate_tts_manifest_exports` | — |
| 542–594 | 53 | 3 | 4 | 5 | `install_local_plugin` | `impl SettingsWindow` |
| 668–698 | 31 | 3 | 4 | 5 | `uninstall_plugin` | `impl SettingsWindow` |
| 512–540 | 29 | 3 | 4 | 5 | `clear_plugin_secret` | `impl SettingsWindow` |
| 1160–1185 | 26 | 3 | 4 | 2 | `theme_mode_button` | `impl SettingsWindow` |
| 256–280 | 25 | 3 | 4 | 5 | `commit_theme_preview` | `impl SettingsWindow` |
| 88–154 | 67 | 2 | 3 | 6 | `new` | `impl SettingsWindow` |
| 156–207 | 52 | 2 | 3 | 6 | `apply_to_workspace` | `impl SettingsWindow` |
| 1040–1066 | 27 | 2 | 3 | 2 | `nav_item` | `impl SettingsWindow` |
| 292–315 | 24 | 2 | 3 | 6 | `reload_themes` | `impl SettingsWindow` |
| 812–831 | 20 | 2 | 3 | 5 | `remember_section` | `impl SettingsWindow` |
| 230–246 | 17 | 2 | 3 | 1 | `preview_theme_variant` | `impl SettingsWindow` |
| 400–440 | 41 | 1 | 2 | 4 | `configure_read_aloud_from_settings` | `impl SettingsWindow` |
| 801–810 | 10 | 1 | 2 | 2 | `apply_editor_font_preset` | `impl SettingsWindow` |
| 209–213 | 5 | 1 | 2 | 1 | `begin_theme_preview` | `impl SettingsWindow` |
| 2316–2403 | 88 | 0 | 1 | 2 | `render` | `impl Render for SettingsWindow` |
| 1068–1120 | 53 | 0 | 1 | 2 | `font_control` | `impl SettingsWindow` |
| 1122–1158 | 37 | 0 | 1 | 1 | `font_size_control` | `impl SettingsWindow` |
| 1005–1038 | 34 | 0 | 1 | 0 | `setting_row` | `impl SettingsWindow` |
| 442–468 | 27 | 0 | 1 | 5 | `clear_read_aloud_consent_for_plugin` | `impl SettingsWindow` |
| 978–1003 | 26 | 0 | 1 | 1 | `control_button` | `impl SettingsWindow` |
| 383–398 | 16 | 0 | 1 | 4 | `run_plugin_command_from_settings` | `impl SettingsWindow` |
| 215–228 | 14 | 0 | 1 | 0 | `preview_theme_mode` | `impl SettingsWindow` |
| 370–381 | 12 | 0 | 1 | 2 | `publish_plugin_catalog` | `impl SettingsWindow` |
| 282–290 | 9 | 0 | 1 | 1 | `cancel_theme_preview` | `impl SettingsWindow` |
| 248–254 | 7 | 0 | 1 | 0 | `preview_default_theme` | `impl SettingsWindow` |
| 786–788 | 3 | 0 | 1 | 0 | `reset_font_family` | `impl SettingsWindow` |

<a id="f9-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

40 node(s), 32 resolved edge(s). 506 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `apply_to_workspace` | 156 | method | 5 | `cycle_font`, `adjust_font`, `set_font_family`, `reset_font_size`, `apply_editor_font_preset` |
| `control_button` | 978 | method | 4 | `font_control`, `font_size_control`, `theme_controls`, `section_content` |
| `begin_theme_preview` | 209 | method | 3 | `preview_theme_mode`, `preview_theme_variant`, `preview_default_theme` |
| `publish_plugin_catalog` | 370 | method | 3 | `install_local_plugin`, `set_plugin_enabled`, `uninstall_plugin` |

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 10 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `commit_theme_preview` | method | 256–280 | — | `impl SettingsWindow` |
| `cancel_theme_preview` | method | 282–290 | pub | `impl SettingsWindow` |
| `reload_themes` | method | 292–315 | — | `impl SettingsWindow` |
| `install_local_theme` | method | 317–368 | — | `impl SettingsWindow` |
| `run_plugin_command_from_settings` | method | 383–398 | — | `impl SettingsWindow` |
| `configure_read_aloud_from_settings` | method | 400–440 | — | `impl SettingsWindow` |
| `clear_read_aloud_consent_for_plugin` | method | 442–468 | — | `impl SettingsWindow` |
| `set_plugin_secret_from_clipboard` | method | 470–510 | — | `impl SettingsWindow` |
| `clear_plugin_secret` | method | 512–540 | — | `impl SettingsWindow` |
| `remember_section` | method | 812–831 | — | `impl SettingsWindow` |

</details>

<a id="f9-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 18 | 32–2403 | 1855 | 77.2% | `validate_tts_manifest_exports`, `new`, `publish_plugin_catalog`, `install_local_plugin` |
| 8 | 156–810 | 148 | 6.2% | `apply_to_workspace`, `cycle_font`, `adjust_font`, `set_font_family` |
| 4 | 209–254 | 43 | 1.8% | `begin_theme_preview`, `preview_theme_mode`, `preview_theme_variant`, `preview_default_theme` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 18 items**

- `validate_tts_manifest_exports` — 32–85
- `new` — 88–154
- `publish_plugin_catalog` — 370–381
- `install_local_plugin` — 542–594
- `set_plugin_enabled` — 596–666
- `uninstall_plugin` — 668–698
- `font_family_for_target` — 751–758
- `render_standalone_font_picker` — 833–976
- `control_button` — 978–1003
- `setting_row` — 1005–1038
- `nav_item` — 1040–1066
- `font_control` — 1068–1120
- `font_size_control` — 1122–1158
- `theme_mode_button` — 1160–1185
- `theme_variant_card` — 1187–1276
- `theme_controls` — 1278–1433
- `section_content` — 1435–2312
- `render` — 2316–2403

**Cluster 2 — 8 items**

- `apply_to_workspace` — 156–207
- `cycle_font` — 700–731
- `adjust_font` — 733–749
- `set_font_family` — 760–775
- `default_font_family` — 777–784
- `reset_font_family` — 786–788
- `reset_font_size` — 790–799
- `apply_editor_font_preset` — 801–810

**Cluster 3 — 4 items**

- `begin_theme_preview` — 209–213
- `preview_theme_mode` — 215–228
- `preview_theme_variant` — 230–246
- `preview_default_theme` — 248–254

</details>

**Name-prefix regions of `impl SettingsWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `section_…` | 1 | 878 | 40.1% | 1435–2312 |
| `theme_…` | 3 | 272 | 12.4% | 1160–1433 |
| `render_…` | 1 | 144 | 6.6% | 833–976 |
| `set_…` | 3 | 128 | 5.9% | 470–775 |
| `install_…` | 2 | 105 | 4.8% | 317–594 |
| `font_…` | 3 | 98 | 4.5% | 751–1158 |
| `new_…` | 1 | 67 | 3.1% | 88–154 |
| `apply_…` | 2 | 62 | 2.8% | 156–810 |
| `clear_…` | 2 | 56 | 2.6% | 442–540 |
| `configure_…` | 1 | 41 | 1.9% | 400–440 |
| `preview_…` | 3 | 38 | 1.7% | 215–254 |
| `setting_…` | 1 | 34 | 1.6% | 1005–1038 |
| `cycle_…` | 1 | 32 | 1.5% | 700–731 |
| `uninstall_…` | 1 | 31 | 1.4% | 668–698 |
| `nav_…` | 1 | 27 | 1.2% | 1040–1066 |
| `control_…` | 1 | 26 | 1.2% | 978–1003 |
| `commit_…` | 1 | 25 | 1.1% | 256–280 |
| `reload_…` | 1 | 24 | 1.1% | 292–315 |
| `remember_…` | 1 | 20 | 0.9% | 812–831 |
| `adjust_…` | 1 | 17 | 0.8% | 733–749 |
| `run_…` | 1 | 16 | 0.7% | 383–398 |
| `reset_…` | 2 | 13 | 0.6% | 786–799 |
| `publish_…` | 1 | 12 | 0.5% | 370–381 |
| `cancel_…` | 1 | 9 | 0.4% | 282–290 |
| `default_…` | 1 | 8 | 0.4% | 777–784 |
| `begin_…` | 1 | 5 | 0.2% | 209–213 |

<a id="f9-docs"></a>

### Documentation coverage

1 / 43 (2.3%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 1 | 0 | 0.0% | 0 |
| method | 39 | 0 | 0.0% | 0 |
| struct | 1 | 1 | 100.0% | 3 |
| impl | 1 | 0 | 0.0% | 0 |
| trait impl | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 2 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 88–154 | pub | method | `new` | `impl SettingsWindow` |
| 282–290 | pub | method | `cancel_theme_preview` | `impl SettingsWindow` |

**Undocumented methods of `impl SettingsWindow`** — 38 of 38 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 88–154 | 67 | `new` |
| 156–207 | 52 | `apply_to_workspace` |
| 209–213 | 5 | `begin_theme_preview` |
| 215–228 | 14 | `preview_theme_mode` |
| 230–246 | 17 | `preview_theme_variant` |
| 248–254 | 7 | `preview_default_theme` |
| 256–280 | 25 | `commit_theme_preview` |
| 282–290 | 9 | `cancel_theme_preview` |
| 292–315 | 24 | `reload_themes` |
| 317–368 | 52 | `install_local_theme` |
| 370–381 | 12 | `publish_plugin_catalog` |
| 383–398 | 16 | `run_plugin_command_from_settings` |
| 400–440 | 41 | `configure_read_aloud_from_settings` |
| 442–468 | 27 | `clear_read_aloud_consent_for_plugin` |
| 470–510 | 41 | `set_plugin_secret_from_clipboard` |
| 512–540 | 29 | `clear_plugin_secret` |
| 542–594 | 53 | `install_local_plugin` |
| 596–666 | 71 | `set_plugin_enabled` |
| 668–698 | 31 | `uninstall_plugin` |
| 700–731 | 32 | `cycle_font` |
| 733–749 | 17 | `adjust_font` |
| 751–758 | 8 | `font_family_for_target` |
| 760–775 | 16 | `set_font_family` |
| 777–784 | 8 | `default_font_family` |
| 786–788 | 3 | `reset_font_family` |
| 790–799 | 10 | `reset_font_size` |
| 801–810 | 10 | `apply_editor_font_preset` |
| 812–831 | 20 | `remember_section` |
| 833–976 | 144 | `render_standalone_font_picker` |
| 978–1003 | 26 | `control_button` |
| 1005–1038 | 34 | `setting_row` |
| 1040–1066 | 27 | `nav_item` |
| 1068–1120 | 53 | `font_control` |
| 1122–1158 | 37 | `font_size_control` |
| 1160–1185 | 26 | `theme_mode_button` |
| 1187–1276 | 90 | `theme_variant_card` |
| 1278–1433 | 156 | `theme_controls` |
| 1435–2312 | 878 | `section_content` |

</details>

<a id="f9-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 10–30 | struct | `SettingsWindow` | `struct SettingsWindow` | Standalone settings root. Settings keep their own presentation state, while every mutatio… |
| 88–154 | method | `new` | `pub fn new(settings: AppSettings, tree_sort: TreeSortMode, available_fonts: Vec<String>, target_workspace: AnyWindowHan…` | — |
| 282–290 | method | `cancel_theme_preview` | `pub fn cancel_theme_preview(&mut self, cx: &mut Context<Self>)` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f9-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 8–8 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L8 — `super::*`

</details>

<a id="f9-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f9-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 47 | 2.0% |
| Comment | 19 | 0.8% |
| Code | 2338 | 97.3% |
| Total | 2404 | 100% |

- Inside a top-level item (attributes and doc comments included): **2399** (99.8%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f9-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl SettingsWindow`.** 38 methods over 2227 lines (92.6% of the file) at 87–2313. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 2404 lines, 11 top-level items, 50 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl SettingsWindow::section_content` is 878 lines** (1435–2312) with 37 branches. Long and branchy: the body is doing several jobs at once.

4. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

5. **2 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f9-docs)

6. **`apply_to_workspace` is called from 5 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

7. **`impl SettingsWindow::section_content` nests 10 deep** (1435–2312). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

8. **`impl SettingsWindow::set_plugin_enabled` nests 10 deep** (596–666). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

9. **`impl SettingsWindow::install_local_theme` nests 8 deep** (317–368). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

10. **Fewer than half of the documentable items are documented** (1 / 43). In a file this size the doc comment is the only thing that survives a move.

11. **9 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f9-index"></a>

### Index A–Z

Every item, alphabetically. 50 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Split out of `window.rs` in iteration 68. The code is m…`` | module attr | 3–3 | 1 | — | ``//! Split out of `window.rs` in iteration 68. The code is moved verbatim; `use super`` |
| `//! The settings window — its own OS window, its own naviga…` | module attr | 1–1 | 1 | — | — |
| ``//! `SettingsSection` / `FontSettingTarget` enums, which th…`` | module attr | 5–5 | 1 | — | — |
| `//! helpers it already used when it lived in the parent mod…` | module attr | 4–4 | 1 | — | — |
| ``//! uses and which therefore stay in `mod.rs`.`` | module attr | 6–6 | 1 | — | — |
| `SettingsWindow` | struct | 10–30 | 21 | pub | — |
| `adjust_font` | method | 733–749 | 17 | — | `impl SettingsWindow` |
| `apply_editor_font_preset` | method | 801–810 | 10 | — | `impl SettingsWindow` |
| `apply_to_workspace` | method | 156–207 | 52 | — | `impl SettingsWindow` |
| `begin_theme_preview` | method | 209–213 | 5 | — | `impl SettingsWindow` |
| `cancel_theme_preview` | method | 282–290 | 9 | pub | `impl SettingsWindow` |
| `clear_plugin_secret` | method | 512–540 | 29 | — | `impl SettingsWindow` |
| `clear_read_aloud_consent_for_plugin` | method | 442–468 | 27 | — | `impl SettingsWindow` |
| `commit_theme_preview` | method | 256–280 | 25 | — | `impl SettingsWindow` |
| `configure_read_aloud_from_settings` | method | 400–440 | 41 | — | `impl SettingsWindow` |
| `control_button` | method | 978–1003 | 26 | — | `impl SettingsWindow` |
| `cycle_font` | method | 700–731 | 32 | — | `impl SettingsWindow` |
| `default_font_family` | method | 777–784 | 8 | — | `impl SettingsWindow` |
| `font_control` | method | 1068–1120 | 53 | — | `impl SettingsWindow` |
| `font_family_for_target` | method | 751–758 | 8 | — | `impl SettingsWindow` |
| `font_size_control` | method | 1122–1158 | 37 | — | `impl SettingsWindow` |
| `impl Render for SettingsWindow` | trait impl | 2315–2404 | 90 | — | — |
| `impl SettingsWindow` | impl | 87–2313 | 2227 | — | — |
| `install_local_plugin` | method | 542–594 | 53 | — | `impl SettingsWindow` |
| `install_local_theme` | method | 317–368 | 52 | — | `impl SettingsWindow` |
| `nav_item` | method | 1040–1066 | 27 | — | `impl SettingsWindow` |
| `new` | method | 88–154 | 67 | pub | `impl SettingsWindow` |
| `preview_default_theme` | method | 248–254 | 7 | — | `impl SettingsWindow` |
| `preview_theme_mode` | method | 215–228 | 14 | — | `impl SettingsWindow` |
| `preview_theme_variant` | method | 230–246 | 17 | — | `impl SettingsWindow` |
| `publish_plugin_catalog` | method | 370–381 | 12 | — | `impl SettingsWindow` |
| `reload_themes` | method | 292–315 | 24 | — | `impl SettingsWindow` |
| `remember_section` | method | 812–831 | 20 | — | `impl SettingsWindow` |
| `render` | method | 2316–2403 | 88 | — | `impl Render for SettingsWindow` |
| `render_standalone_font_picker` | method | 833–976 | 144 | — | `impl SettingsWindow` |
| `reset_font_family` | method | 786–788 | 3 | — | `impl SettingsWindow` |
| `reset_font_size` | method | 790–799 | 10 | — | `impl SettingsWindow` |
| `run_plugin_command_from_settings` | method | 383–398 | 16 | — | `impl SettingsWindow` |
| `section_content` | method | 1435–2312 | 878 | — | `impl SettingsWindow` |
| `set_font_family` | method | 760–775 | 16 | — | `impl SettingsWindow` |
| `set_plugin_enabled` | method | 596–666 | 71 | — | `impl SettingsWindow` |
| `set_plugin_secret_from_clipboard` | method | 470–510 | 41 | — | `impl SettingsWindow` |
| `setting_row` | method | 1005–1038 | 34 | — | `impl SettingsWindow` |
| `super::*` | use | 8–8 | 1 | — | `super` |
| `theme_controls` | method | 1278–1433 | 156 | — | `impl SettingsWindow` |
| `theme_mode_button` | method | 1160–1185 | 26 | — | `impl SettingsWindow` |
| `theme_variant_card` | method | 1187–1276 | 90 | — | `impl SettingsWindow` |
| `uninstall_plugin` | method | 668–698 | 31 | — | `impl SettingsWindow` |
| `validate_tts_manifest_exports` | fn | 32–85 | 54 | — | — |

</details>

<a id="f9-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/settings.rs` -o `crates/app/src/ui/window/settings.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f10"></a>

## File 11 — `crates/app/src/ui/window/table_layout.rs`

<a id="f10-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 142 |
| Bytes | 5329 (5.2 KiB) |
| Top-level items | 8 |
| Items (nested included) | 8 |
| Functions & methods | 3 |
| Free functions | 3 — 3 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 3 / 3 (100.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `table_column_metrics_px` — 59 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f10-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 3 | 133 | 93.7% |
| use | 1 | 1 | 0.7% |
| module attr | 4 | 4 | 2.8% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 3 — `&self` 0, `&mut self` 0, `self` 0, no receiver 3, `async` 0
- **Visibility**: 0 `pub`, 3 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 3 / 3 (100.0%) of documentable items

<a id="f10-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use table_layout::*;`… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–48          41  fn            pub(super)   measure_table_text                                               
    50–108         59  fn            pub(super)   table_column_metrics_px                                          
   110–142         33  fn            pub(super)   table_cell_box_widths                                            
```

<a id="f10-impls"></a>

### Impls

_No impl blocks._

<a id="f10-traits"></a>

### Traits

_No trait definitions._

<a id="f10-fns"></a>

### Free functions

3 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–48 | 41 | pub(super) | 3 | 2 | `measure_table_text` | Shape `text` as a single unwrapped line and return its width in pixels. |
| 50–108 | 59 | pub(super) | 2 | 1 | `table_column_metrics_px` | Measure — or reuse — the min-content and max-content pixel width of every column of one table. |
| 110–142 | 33 | pub(super) | 1 | 4 | `table_cell_box_widths` | Split the width a table row has to fill into one border-box width per cell. |

<a id="f10-types"></a>

### Types

_No type definitions._

<a id="f10-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f10-mods"></a>

### Modules

_No modules._

<a id="f10-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f10-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f10-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 50–108 | 59 | pub(super) | — | 2 | 1 | `table_column_metrics_px` | — |
| 8–48 | 41 | pub(super) | — | 3 | 2 | `measure_table_text` | — |
| 110–142 | 33 | pub(super) | — | 1 | 4 | `table_cell_box_widths` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 110–142 | 33 | 4 | 1 | `table_cell_box_widths` | — |
| 8–48 | 41 | 2 | 3 | `measure_table_text` | — |
| 50–108 | 59 | 1 | 2 | `table_column_metrics_px` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 8–48 | 41 | 3 | 4 | 2 | `measure_table_text` | — |
| 50–108 | 59 | 2 | 3 | 1 | `table_column_metrics_px` | — |
| 110–142 | 33 | 1 | 2 | 4 | `table_cell_box_widths` | — |

<a id="f10-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

3 node(s), 1 resolved edge(s). 24 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 1 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `table_cell_box_widths` | fn | 110–142 | pub(super) | — |

</details>

<a id="f10-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f10-docs"></a>

### Documentation coverage

3 / 3 (100.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 3 | 3 | 100.0% | 22 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f10-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–48 | pub(super) | fn | `measure_table_text` | `pub(super) fn measure_table_text(text: &str, font_family: &str, font_size: f32, weight: FontWeight, window: &mut Window…` |
| 50–108 | pub(super) | fn | `table_column_metrics_px` | `pub(super) fn table_column_metrics_px(columns: &Arc<MarkdownTableColumns>, cache: &Rc<RefCell<EditorTableMetricsCache>>…` |
| 110–142 | pub(super) | fn | `table_cell_box_widths` | `pub(super) fn table_cell_box_widths(min: &[f32], max: &[f32], readable_width: f32, cell_padding: f32) -> Vec<f32>` |

<a id="f10-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f10-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f10-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 4 | 2.8% |
| Comment | 31 | 21.8% |
| Code | 107 | 75.4% |
| Total | 142 | 100% |

- Inside a top-level item (attributes and doc comments included): **138** (97.2%)
- Outside every top-level item: **4** — 4 blank, 0 comment, 0 code

<a id="f10-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f10-index"></a>

### Index A–Z

Every item, alphabetically. 8 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use table_layout:…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use table_layout`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `measure_table_text` | fn | 8–48 | 41 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `table_cell_box_widths` | fn | 110–142 | 33 | pub(super) | — |
| `table_column_metrics_px` | fn | 50–108 | 59 | pub(super) | — |

</details>

<a id="f10-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/table_layout.rs` -o `crates/app/src/ui/window/table_layout.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f11"></a>

## File 12 — `crates/app/src/ui/window/tests.rs`

<a id="f11-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 1738 |
| Bytes | 75908 (74.1 KiB) |
| Top-level items | 69 |
| Items (nested included) | 76 |
| Functions & methods | 71 |
| Free functions | 66 — 66 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 0 |
| Types | 1 |
| Traits | 0 |
| Tests | 57 in 0 test module(s) |
| Doc coverage | 35 / 75 (46.7%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 4 in production code, 233 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `3c23268` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` — 65 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl PageSim` | impl | 58–116 | 59 | 3.4% | 5 items |
| `PageSim` | struct | 44–56 | 13 | 0.7% | 4 members |

<a id="f11-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 66 | 1597 | 91.9% |
| method | 5 | 53 | 3.0% |
| struct | 1 | 13 | 0.7% |
| impl | 1 | 59 | 3.4% |
| const | 2 | 2 | 0.1% |
| use | 1 | 1 | 0.1% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 71 — `&self` 5, `&mut self` 0, `self` 0, no receiver 66, `async` 0
- **Visibility**: 0 `pub`, 0 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 76 private
- **Tests**: 57 covering 1445 lines (83.1%) of the file
- **Documentation**: 35 / 75 (46.7%) of documentable items

<a id="f11-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  use           —            super::*                                                         
     3–16          14  fn            —            find_counter_reads_as_a_sentence_and_clamps_a_stale_index        
    18–42          25  fn            —            a_page_step_is_one_viewport_less_the_overlap                     
    44–56          13  struct        —            PageSim                                                          
    58–116         59  impl          —            impl PageSim                                                     → [impl](#f11-at-58)
   118–127         10  fn            —            page_sim                                                         
   129–139         11  fn            —            page_frame_lags                                                  
   141–195         55  fn            —            five_pages_down_and_five_pages_back_return_to_the_origin         
   197–225         29  fn            —            every_page_keeps_the_same_overlap                                
   227–270         44  fn            —            a_page_step_is_the_same_distance_however_old_the_frame_is        
   272–313         42  fn            —            a_page_target_lands_inside_the_block_that_contains_it            
   315–327         13  fn            —            two_page_offsets_are_the_same_only_within_a_sub_pixel            
   329–350         22  fn            —            animated_page_turn                                               
   352–361         10  fn            —            page_frame_steps                                                 
   363–415         53  fn            —            assert_page_turn_is_one_motion                                   
   417–462         46  fn            —            a_page_turn_animates_as_one_decelerating_motion_in_both_directi… 
   464–505         42  fn            —            the_old_line_interpolation_slips_after_the_animation_ends        
   507–546         40  fn            —            a_page_up_animates_from_the_reader_onto_the_remembered_position  
   548–611         64  fn            —            find_bar_columns_leave_a_usable_field_width_on_both_rows         
   613–656         44  fn            —            a_match_is_split_into_one_segment_per_visual_row                 
   658–693         36  fn            —            find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an… 
   695–729         35  fn            —            a_rows_visible_text_never_contains_a_line_ending                 
   731–784         54  fn            —            a_replacement_is_summarised_in_characters                        
   786–797         12  fn            —            rename_edit                                                      
   799–805          7  fn            —            plain_editor_paste_preserves_blank_lines_and_only_normalizes_li… 
   807–813          7  fn            —            rename_normalization_trims_only_outer_unicode_whitespace         
   815–830         16  fn            —            rename_selection_replacement_is_utf8_safe_and_collapses_to_new_… 
   832–859         28  fn            —            spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word 
   861–875         15  fn            —            spellcheck_rebase_drops_ranges_crossed_by_deletion               
   877–881          5  fn            —            external_save_suggestion_is_cross_platform_safe                  
   883–891          9  fn            —            rename_delete_selection_handles_reverse_selection                
   893–911         19  fn            —            platform_utf16_boundary_adapter_only_repairs_surrogate_split     
   913–930         18  fn            —            selected_character_count_is_utf8_safe_and_normalizes_reverse_se… 
   932–955         24  fn            —            activity_rail_order_keeps_sections_local_and_new_items_stable    
   957–980         24  fn            —            activity_rail_order_retains_hidden_plugin_position_during_visib… 
   982–987          6  fn            —            minimap_wheel_accelerates_and_preserves_native_scroll_direction  
   989–1051        63  fn            —            read_aloud_highlight_follows_the_plan_and_an_explicitly_accepte… 
  1053–1067        15  fn            —            live_temporary_edits_override_a_persisted_synced_status          
  1069–1075         7  fn            —            document_scrollbar_progress_uses_stable_whole_document_units     
  1077–1093        17  fn            —            the_visible_source_lines_account_for_wrapping                    
  1095–1159        65  fn            —            a_scrollbar_unit_survives_the_round_trip_through_a_block_offset  
  1161–1171        11  fn            —            a_stable_block_height_is_at_least_one_row                        
  1173–1225        53  fn            —            editor_scrollbar_frame_units_never_alternate_authorities_during… 
  1227–1272        46  fn            —            editor_scrollbar_frame_units_withhold_a_stale_document_end_claim 
  1274–1336        63  fn            —            a_hand_drag_names_its_own_position_and_keeps_the_end_claim       
  1338–1384        47  fn            —            a_block_is_as_tall_as_its_wrapped_lines_paint                    
  1386–1395        10  fn            —            pointer_row                                                      
  1397–1411        15  fn            —            pointer_cell                                                     
  1413–1421         9  fn            —            row_bounds                                                       
  1423–1453        31  fn            —            drag_selection_resolves_the_closest_row_outside_the_painted_band 
  1455–1499        45  fn            —            a_table_row_answers_with_the_cell_under_the_pointer              
  1501–1542        42  fn            —            drag_selection_autoscroll_ramps_from_the_viewport_edges          
  1544–1549         6  fn            —            caret_visibility_scroll_delta_only_moves_after_crossing_viewpor… 
  1551–1555         5  fn            —            edit_reveal_never_recenters_a_caret_that_is_already_visible      
  1557–1567        11  fn            —            platform_text_input_prefers_nonempty_editor_selection_over_coll… 
  1569–1575         7  fn            —            list_prefix_source_positions_map_to_body_visual_column_zero      
  1577–1583         7  fn            —            rename_double_click_word_range_is_utf8_safe_and_reaches_first_b… 
  1585–1593         9  fn            —            word_range_utf16_matches_the_rename_segmenter_in_field_offsets   
  1595–1603         9  fn            —            word_range_utf16_counts_astral_characters_as_surrogate_pairs     
  1605–1620        16  fn            —            word_range_utf16_stays_inside_the_field_and_on_its_boundaries    
  1622–1631        10  fn            —            code_block_header_controls_are_owned_only_by_opening_fence       
  1633–1640         8  fn            —            code_block_copy_range_does_not_skip_source_without_opening_newl… 
  1642–1660        19  fn            —            code_block_rounding_is_stable_when_fence_markers_toggle          
  1662–1674        13  fn            —            match_centred_window_keeps_the_match_and_spends_the_slack_befor… 
  1676–1686        11  fn            —            match_centred_window_places_the_match_left_of_centre             
  1688–1695         8  fn            —            match_centred_window_never_clips_the_front_of_a_long_match       
  1697–1702         6  fn            —            match_centred_window_clamps_at_the_end_of_the_value              
  1704–1713        10  fn            —            match_centred_window_refuses_degenerate_inputs                   
  1715–1738        24  fn            —            match_centred_window_is_a_strict_subrange_of_the_value           
```

<a id="f11-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl PageSim`](#f11-at-58) | impl | 58–116 | 59 | 3.4% | 5 | 5 |

<a id="f11-at-58"></a>

#### `impl PageSim` — lines 58–116 · 59 lines · 5 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 59–61 | 3 | — | &self | 0 | 0 | `top_of` | — |
| 63–67 | 5 | — | &self | 0 | 0 | `content` | The absolute content offset a `ListOffset` names — the only quantity that can be compared |
| 69–88 | 20 | — | &self | 2 | 2 | `offset_at` | The inverse of [`Self::content`]: the `ListOffset` that puts content offset `content` at |
| 90–101 | 12 | — | &self | 1 | 1 | `rows` | — |
| 103–115 | 13 | — | &self | 0 | 0 | `page_down` | One page down, through the real functions, with `snapshot` the frame they are given. |

<a id="f11-traits"></a>

### Traits

_No trait definitions._

<a id="f11-fns"></a>

### Free functions

66 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 3–16 | 14 | — | 0 | 0 | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | test · The find counter reads as a sentence, and it never names a hit the match set does not have. |
| 18–42 | 25 | — | 1 | 1 | `a_page_step_is_one_viewport_less_the_overlap` | test · A page turn is one viewport less the overlap, and the overlap is the same distance on every |
| 118–127 | 10 | — | 0 | 1 | `page_sim` | — |
| 129–139 | 11 | — | 0 | 0 | `page_frame_lags` | How far behind the reader the frame a turn measures against can be, in pixels. |
| 141–195 | 55 | — | 4 | 3 | `five_pages_down_and_five_pages_back_return_to_the_origin` | test · Five page downs move the viewport by exactly five steps, and five page ups return to the |
| 197–225 | 29 | — | 2 | 3 | `every_page_keeps_the_same_overlap` | test · The overlap is a real distance on every page: the previous screen's bottom always ends up |
| 227–270 | 44 | — | 2 | 2 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | test · A page step names the same content position however old the frame it was measured against. |
| 272–313 | 42 | — | 0 | 0 | `a_page_target_lands_inside_the_block_that_contains_it` | test · The page target is named as the painted block that *contains* the target y plus the pixel |
| 315–327 | 13 | — | 0 | 1 | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | test · Two offsets name the same position only within the sub-pixel slack a layout round trip can |
| 329–350 | 22 | — | 1 | 4 | `animated_page_turn` | The content positions one animated turn passes through, ending on the landing. |
| 352–361 | 10 | — | 1 | 1 | `page_frame_steps` | The distance each frame of a turn moved, the first measured from the reader's own position. |
| 363–415 | 53 | — | 2 | 1 | `assert_page_turn_is_one_motion` | Assert the three things a page turn has to be, from one place so both directions are held to |
| 417–462 | 46 | — | 2 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | test · A page turn animates as one motion: it starts on the reader, ends on the landing, and slows |
| 464–505 | 42 | — | 2 | 4 | `the_old_line_interpolation_slips_after_the_animation_ends` | test · The mechanism this replaced, kept as a test that fails if the fix is undone. |
| 507–546 | 40 | — | 3 | 2 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | test · A page down and the page up that undoes it are inverses, animation included. |
| 548–611 | 64 | — | 1 | 1 | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | test · The find bar's two rows walk one column template, so the field -- the only flexible column -- |
| 613–656 | 44 | — | 0 | 0 | `a_match_is_split_into_one_segment_per_visual_row` | test · A match that soft-wraps is one outline per visual row, and the row split follows the same |
| 658–693 | 36 | — | 1 | 1 | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | test · The pattern's syntax is shaded one character at a time, and an escape protects what follows. |
| 695–729 | 35 | — | 2 | 2 | `a_rows_visible_text_never_contains_a_line_ending` | test · A row's visible text never contains a line ending, which is what lets `range_row_rects` treat |
| 731–784 | 54 | — | 0 | 0 | `a_replacement_is_summarised_in_characters` | test · The strip reports a replacement in characters, on both sides of the edit, and only a batch |
| 786–797 | 12 | — | 0 | 0 | `rename_edit` | — |
| 799–805 | 7 | — | 0 | 0 | `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | test |
| 807–813 | 7 | — | 0 | 0 | `rename_normalization_trims_only_outer_unicode_whitespace` | test |
| 815–830 | 16 | — | 0 | 0 | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | test |
| 832–859 | 28 | — | 0 | 0 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | test |
| 861–875 | 15 | — | 0 | 0 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | test |
| 877–881 | 5 | — | 0 | 0 | `external_save_suggestion_is_cross_platform_safe` | test |
| 883–891 | 9 | — | 0 | 0 | `rename_delete_selection_handles_reverse_selection` | test |
| 893–911 | 19 | — | 0 | 0 | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | test |
| 913–930 | 18 | — | 0 | 0 | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | test |
| 932–955 | 24 | — | 0 | 0 | `activity_rail_order_keeps_sections_local_and_new_items_stable` | test |
| 957–980 | 24 | — | 0 | 0 | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | test |
| 982–987 | 6 | — | 0 | 0 | `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | test |
| 989–1051 | 63 | — | 0 | 0 | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | test · Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the |
| 1053–1067 | 15 | — | 0 | 0 | `live_temporary_edits_override_a_persisted_synced_status` | test |
| 1069–1075 | 7 | — | 0 | 0 | `document_scrollbar_progress_uses_stable_whole_document_units` | test |
| 1077–1093 | 17 | — | 0 | 0 | `the_visible_source_lines_account_for_wrapping` | test · Iteration 65: the thumb's extent is measured in the source lines a viewport really shows, not |
| 1095–1159 | 65 | — | 7 | 4 | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | test · Iteration 63 correction: the thumb's progress and a drag's target are the two directions of |
| 1161–1171 | 11 | — | 0 | 0 | `a_stable_block_height_is_at_least_one_row` | test · The block height is one definition, and it never collapses to zero — a zero height would divide |
| 1173–1225 | 53 | — | 2 | 2 | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | test · Iteration 47: a wheel gesture must never make the scrollbar thumb or the minimap marker |
| 1227–1272 | 46 | — | 2 | 2 | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | test · Iteration 47: the measured capture supplies the position, but only a capture taken at the |
| 1274–1336 | 63 | — | 1 | 1 | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | test · Iteration 63 second correction: while a **hand** owns the editor's scroll, the position is the |
| 1338–1384 | 47 | — | 0 | 2 | `a_block_is_as_tall_as_its_wrapped_lines_paint` | test · Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose |
| 1386–1395 | 10 | — | 0 | 0 | `pointer_row` | — |
| 1397–1411 | 15 | — | 0 | 0 | `pointer_cell` | One table cell as the pointer sees it. The layout is an empty one: which cell answers for a |
| 1413–1421 | 9 | — | 0 | 0 | `row_bounds` | — |
| 1423–1453 | 31 | — | 0 | 1 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | test · Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the |
| 1455–1499 | 45 | — | 0 | 2 | `a_table_row_answers_with_the_cell_under_the_pointer` | test · Iteration 63: a rendered Markdown table row has no layout of its own — the table places the |
| 1501–1542 | 42 | — | 0 | 0 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | test · Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of |
| 1544–1549 | 6 | — | 0 | 0 | `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | test |
| 1551–1555 | 5 | — | 0 | 0 | `edit_reveal_never_recenters_a_caret_that_is_already_visible` | test |
| 1557–1567 | 11 | — | 0 | 0 | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | test |
| 1569–1575 | 7 | — | 0 | 0 | `list_prefix_source_positions_map_to_body_visual_column_zero` | test |
| 1577–1583 | 7 | — | 0 | 0 | `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | test |
| 1585–1593 | 9 | — | 0 | 0 | `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | test |
| 1595–1603 | 9 | — | 0 | 0 | `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | test |
| 1605–1620 | 16 | — | 2 | 2 | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | test |
| 1622–1631 | 10 | — | 0 | 0 | `code_block_header_controls_are_owned_only_by_opening_fence` | test |
| 1633–1640 | 8 | — | 0 | 0 | `code_block_copy_range_does_not_skip_source_without_opening_newline` | test |
| 1642–1660 | 19 | — | 0 | 1 | `code_block_rounding_is_stable_when_fence_markers_toggle` | test |
| 1662–1674 | 13 | — | 0 | 0 | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | test |
| 1676–1686 | 11 | — | 0 | 0 | `match_centred_window_places_the_match_left_of_centre` | test |
| 1688–1695 | 8 | — | 0 | 0 | `match_centred_window_never_clips_the_front_of_a_long_match` | test |
| 1697–1702 | 6 | — | 0 | 0 | `match_centred_window_clamps_at_the_end_of_the_value` | test |
| 1704–1713 | 10 | — | 0 | 0 | `match_centred_window_refuses_degenerate_inputs` | test |
| 1715–1738 | 24 | — | 3 | 4 | `match_centred_window_is_a_strict_subrange_of_the_value` | test |

<a id="f11-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 44–56 | 13 | — | struct | `PageSim` | 4 | — | A stand-in for the virtual list: fixed-height blocks, and the item boxes the list would p… |

<a id="f11-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `PageSim` struct | field | `heights` | `Vec<f32>` | 52 | — | — |
| `PageSim` struct | field | `viewport_top` | `f32` | 53 | — | — |
| `PageSim` struct | field | `viewport_height` | `f32` | 54 | — | — |
| `PageSim` struct | field | `overlap` | `f32` | 55 | — | — |

<a id="f11-mods"></a>

### Modules

_No modules._

<a id="f11-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 1183–1183 | — | const | `STABLE_STEP` | `const STABLE_STEP: f32` | — |
| 1184–1184 | — | const | `MEASURED_STEP` | `const MEASURED_STEP: f32` | — |

<a id="f11-tests"></a>

### Tests

57 test item(s) over 1445 lines (83.1%) in 0 test module(s).

| Lines | Len | Module | Test | Flags | Doc |
| --- | ---: | --- | --- | --- | --- |
| 3–16 | 14 | — | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | — | The find counter reads as a sentence, and it never names a hit the match set does not have. |
| 18–42 | 25 | — | `a_page_step_is_one_viewport_less_the_overlap` | — | A page turn is one viewport less the overlap, and the overlap is the same distance on every |
| 141–195 | 55 | — | `five_pages_down_and_five_pages_back_return_to_the_origin` | — | Five page downs move the viewport by exactly five steps, and five page ups return to the |
| 197–225 | 29 | — | `every_page_keeps_the_same_overlap` | — | The overlap is a real distance on every page: the previous screen's bottom always ends up |
| 227–270 | 44 | — | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — | A page step names the same content position however old the frame it was measured against. |
| 272–313 | 42 | — | `a_page_target_lands_inside_the_block_that_contains_it` | — | The page target is named as the painted block that *contains* the target y plus the pixel |
| 315–327 | 13 | — | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | — | Two offsets name the same position only within the sub-pixel slack a layout round trip can |
| 417–462 | 46 | — | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — | A page turn animates as one motion: it starts on the reader, ends on the landing, and slows |
| 464–505 | 42 | — | `the_old_line_interpolation_slips_after_the_animation_ends` | — | The mechanism this replaced, kept as a test that fails if the fix is undone. |
| 507–546 | 40 | — | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — | A page down and the page up that undoes it are inverses, animation included. |
| 548–611 | 64 | — | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | — | The find bar's two rows walk one column template, so the field -- the only flexible column -- |
| 613–656 | 44 | — | `a_match_is_split_into_one_segment_per_visual_row` | — | A match that soft-wraps is one outline per visual row, and the row split follows the same |
| 658–693 | 36 | — | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | — | The pattern's syntax is shaded one character at a time, and an escape protects what follows. |
| 695–729 | 35 | — | `a_rows_visible_text_never_contains_a_line_ending` | — | A row's visible text never contains a line ending, which is what lets `range_row_rects` treat |
| 731–784 | 54 | — | `a_replacement_is_summarised_in_characters` | — | The strip reports a replacement in characters, on both sides of the edit, and only a batch |
| 799–805 | 7 | — | `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | — | — |
| 807–813 | 7 | — | `rename_normalization_trims_only_outer_unicode_whitespace` | — | — |
| 815–830 | 16 | — | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | — | — |
| 832–859 | 28 | — | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — | — |
| 861–875 | 15 | — | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — | — |
| 877–881 | 5 | — | `external_save_suggestion_is_cross_platform_safe` | — | — |
| 883–891 | 9 | — | `rename_delete_selection_handles_reverse_selection` | — | — |
| 893–911 | 19 | — | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | — | — |
| 913–930 | 18 | — | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | — | — |
| 932–955 | 24 | — | `activity_rail_order_keeps_sections_local_and_new_items_stable` | — | — |
| 957–980 | 24 | — | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | — | — |
| 982–987 | 6 | — | `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | — | — |
| 989–1051 | 63 | — | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | — | Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the |
| 1053–1067 | 15 | — | `live_temporary_edits_override_a_persisted_synced_status` | — | — |
| 1069–1075 | 7 | — | `document_scrollbar_progress_uses_stable_whole_document_units` | — | — |
| 1077–1093 | 17 | — | `the_visible_source_lines_account_for_wrapping` | — | Iteration 65: the thumb's extent is measured in the source lines a viewport really shows, not |
| 1095–1159 | 65 | — | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | — | Iteration 63 correction: the thumb's progress and a drag's target are the two directions of |
| 1161–1171 | 11 | — | `a_stable_block_height_is_at_least_one_row` | — | The block height is one definition, and it never collapses to zero — a zero height would divide |
| 1173–1225 | 53 | — | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | — | Iteration 47: a wheel gesture must never make the scrollbar thumb or the minimap marker |
| 1227–1272 | 46 | — | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | — | Iteration 47: the measured capture supplies the position, but only a capture taken at the |
| 1274–1336 | 63 | — | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | — | Iteration 63 second correction: while a **hand** owns the editor's scroll, the position is the |
| 1338–1384 | 47 | — | `a_block_is_as_tall_as_its_wrapped_lines_paint` | — | Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose |
| 1423–1453 | 31 | — | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — | Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the |
| 1455–1499 | 45 | — | `a_table_row_answers_with_the_cell_under_the_pointer` | — | Iteration 63: a rendered Markdown table row has no layout of its own — the table places the |
| 1501–1542 | 42 | — | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — | Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of |
| 1544–1549 | 6 | — | `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | — | — |
| 1551–1555 | 5 | — | `edit_reveal_never_recenters_a_caret_that_is_already_visible` | — | — |
| 1557–1567 | 11 | — | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | — | — |
| 1569–1575 | 7 | — | `list_prefix_source_positions_map_to_body_visual_column_zero` | — | — |
| 1577–1583 | 7 | — | `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | — | — |
| 1585–1593 | 9 | — | `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | — | — |
| 1595–1603 | 9 | — | `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | — | — |
| 1605–1620 | 16 | — | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | — | — |
| 1622–1631 | 10 | — | `code_block_header_controls_are_owned_only_by_opening_fence` | — | — |
| 1633–1640 | 8 | — | `code_block_copy_range_does_not_skip_source_without_opening_newline` | — | — |
| 1642–1660 | 19 | — | `code_block_rounding_is_stable_when_fence_markers_toggle` | — | — |
| 1662–1674 | 13 | — | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | — | — |
| 1676–1686 | 11 | — | `match_centred_window_places_the_match_left_of_centre` | — | — |
| 1688–1695 | 8 | — | `match_centred_window_never_clips_the_front_of_a_long_match` | — | — |
| 1697–1702 | 6 | — | `match_centred_window_clamps_at_the_end_of_the_value` | — | — |
| 1704–1713 | 10 | — | `match_centred_window_refuses_degenerate_inputs` | — | — |
| 1715–1738 | 24 | — | `match_centred_window_is_a_strict_subrange_of_the_value` | — | — |

<a id="f11-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1095–1159 | 65 | — | — | 7 | 4 | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | — |
| 548–611 | 64 | — | — | 1 | 1 | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | — |
| 989–1051 | 63 | — | — | 0 | 0 | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | — |
| 1274–1336 | 63 | — | — | 1 | 1 | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | — |
| 141–195 | 55 | — | — | 4 | 3 | `five_pages_down_and_five_pages_back_return_to_the_origin` | — |
| 731–784 | 54 | — | — | 0 | 0 | `a_replacement_is_summarised_in_characters` | — |
| 363–415 | 53 | — | — | 2 | 1 | `assert_page_turn_is_one_motion` | — |
| 1173–1225 | 53 | — | — | 2 | 2 | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | — |
| 1338–1384 | 47 | — | — | 0 | 2 | `a_block_is_as_tall_as_its_wrapped_lines_paint` | — |
| 417–462 | 46 | — | — | 2 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — |
| 1227–1272 | 46 | — | — | 2 | 2 | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | — |
| 1455–1499 | 45 | — | — | 0 | 2 | `a_table_row_answers_with_the_cell_under_the_pointer` | — |
| 227–270 | 44 | — | — | 2 | 2 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — |
| 613–656 | 44 | — | — | 0 | 0 | `a_match_is_split_into_one_segment_per_visual_row` | — |
| 272–313 | 42 | — | — | 0 | 0 | `a_page_target_lands_inside_the_block_that_contains_it` | — |
| 464–505 | 42 | — | — | 2 | 4 | `the_old_line_interpolation_slips_after_the_animation_ends` | — |
| 1501–1542 | 42 | — | — | 0 | 0 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — |
| 507–546 | 40 | — | — | 3 | 2 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — |
| 658–693 | 36 | — | — | 1 | 1 | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | — |
| 695–729 | 35 | — | — | 2 | 2 | `a_rows_visible_text_never_contains_a_line_ending` | — |
| 1423–1453 | 31 | — | — | 0 | 1 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — |
| 197–225 | 29 | — | — | 2 | 3 | `every_page_keeps_the_same_overlap` | — |
| 832–859 | 28 | — | — | 0 | 0 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — |
| 18–42 | 25 | — | — | 1 | 1 | `a_page_step_is_one_viewport_less_the_overlap` | — |
| 932–955 | 24 | — | — | 0 | 0 | `activity_rail_order_keeps_sections_local_and_new_items_stable` | — |
| 957–980 | 24 | — | — | 0 | 0 | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | — |
| 1715–1738 | 24 | — | — | 3 | 4 | `match_centred_window_is_a_strict_subrange_of_the_value` | — |
| 329–350 | 22 | — | — | 1 | 4 | `animated_page_turn` | — |
| 69–88 | 20 | — | &self | 2 | 2 | `offset_at` | `impl PageSim` |
| 893–911 | 19 | — | — | 0 | 0 | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | — |
| 1642–1660 | 19 | — | — | 0 | 1 | `code_block_rounding_is_stable_when_fence_markers_toggle` | — |
| 913–930 | 18 | — | — | 0 | 0 | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | — |
| 1077–1093 | 17 | — | — | 0 | 0 | `the_visible_source_lines_account_for_wrapping` | — |
| 815–830 | 16 | — | — | 0 | 0 | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | — |
| 1605–1620 | 16 | — | — | 2 | 2 | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | — |
| 861–875 | 15 | — | — | 0 | 0 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — |
| 1053–1067 | 15 | — | — | 0 | 0 | `live_temporary_edits_override_a_persisted_synced_status` | — |
| 1397–1411 | 15 | — | — | 0 | 0 | `pointer_cell` | — |
| 3–16 | 14 | — | — | 0 | 0 | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | — |
| 103–115 | 13 | — | &self | 0 | 0 | `page_down` | `impl PageSim` |

_Showing 40 of 71 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 1095–1159 | 65 | 4 | 7 | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | — |
| 464–505 | 42 | 4 | 2 | `the_old_line_interpolation_slips_after_the_animation_ends` | — |
| 1715–1738 | 24 | 4 | 3 | `match_centred_window_is_a_strict_subrange_of_the_value` | — |
| 329–350 | 22 | 4 | 1 | `animated_page_turn` | — |
| 141–195 | 55 | 3 | 4 | `five_pages_down_and_five_pages_back_return_to_the_origin` | — |
| 197–225 | 29 | 3 | 2 | `every_page_keeps_the_same_overlap` | — |
| 1173–1225 | 53 | 2 | 2 | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | — |
| 1338–1384 | 47 | 2 | 0 | `a_block_is_as_tall_as_its_wrapped_lines_paint` | — |
| 417–462 | 46 | 2 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — |
| 1227–1272 | 46 | 2 | 2 | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | — |
| 1455–1499 | 45 | 2 | 0 | `a_table_row_answers_with_the_cell_under_the_pointer` | — |
| 227–270 | 44 | 2 | 2 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — |
| 507–546 | 40 | 2 | 3 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — |
| 695–729 | 35 | 2 | 2 | `a_rows_visible_text_never_contains_a_line_ending` | — |
| 69–88 | 20 | 2 | 2 | `offset_at` | `impl PageSim` |
| 1605–1620 | 16 | 2 | 2 | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | — |
| 548–611 | 64 | 1 | 1 | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | — |
| 1274–1336 | 63 | 1 | 1 | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | — |
| 363–415 | 53 | 1 | 2 | `assert_page_turn_is_one_motion` | — |
| 658–693 | 36 | 1 | 1 | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | — |
| 1423–1453 | 31 | 1 | 0 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — |
| 18–42 | 25 | 1 | 1 | `a_page_step_is_one_viewport_less_the_overlap` | — |
| 1642–1660 | 19 | 1 | 0 | `code_block_rounding_is_stable_when_fence_markers_toggle` | — |
| 315–327 | 13 | 1 | 0 | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | — |
| 90–101 | 12 | 1 | 1 | `rows` | `impl PageSim` |
| 118–127 | 10 | 1 | 0 | `page_sim` | — |
| 352–361 | 10 | 1 | 1 | `page_frame_steps` | — |
| 989–1051 | 63 | 0 | 0 | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | — |
| 731–784 | 54 | 0 | 0 | `a_replacement_is_summarised_in_characters` | — |
| 613–656 | 44 | 0 | 0 | `a_match_is_split_into_one_segment_per_visual_row` | — |
| 272–313 | 42 | 0 | 0 | `a_page_target_lands_inside_the_block_that_contains_it` | — |
| 1501–1542 | 42 | 0 | 0 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — |
| 832–859 | 28 | 0 | 0 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — |
| 932–955 | 24 | 0 | 0 | `activity_rail_order_keeps_sections_local_and_new_items_stable` | — |
| 957–980 | 24 | 0 | 0 | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | — |
| 893–911 | 19 | 0 | 0 | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | — |
| 913–930 | 18 | 0 | 0 | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | — |
| 1077–1093 | 17 | 0 | 0 | `the_visible_source_lines_account_for_wrapping` | — |
| 815–830 | 16 | 0 | 0 | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | — |
| 861–875 | 15 | 0 | 0 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — |

_Showing 40 of 71 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 1095–1159 | 65 | 7 | 8 | 4 | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | — |
| 141–195 | 55 | 4 | 5 | 3 | `five_pages_down_and_five_pages_back_return_to_the_origin` | — |
| 507–546 | 40 | 3 | 4 | 2 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — |
| 1715–1738 | 24 | 3 | 4 | 4 | `match_centred_window_is_a_strict_subrange_of_the_value` | — |
| 1173–1225 | 53 | 2 | 3 | 2 | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | — |
| 363–415 | 53 | 2 | 3 | 1 | `assert_page_turn_is_one_motion` | — |
| 417–462 | 46 | 2 | 3 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — |
| 1227–1272 | 46 | 2 | 3 | 2 | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | — |
| 227–270 | 44 | 2 | 3 | 2 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — |
| 464–505 | 42 | 2 | 3 | 4 | `the_old_line_interpolation_slips_after_the_animation_ends` | — |
| 695–729 | 35 | 2 | 3 | 2 | `a_rows_visible_text_never_contains_a_line_ending` | — |
| 197–225 | 29 | 2 | 3 | 3 | `every_page_keeps_the_same_overlap` | — |
| 69–88 | 20 | 2 | 3 | 2 | `offset_at` | `impl PageSim` |
| 1605–1620 | 16 | 2 | 3 | 2 | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | — |
| 548–611 | 64 | 1 | 2 | 1 | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | — |
| 1274–1336 | 63 | 1 | 2 | 1 | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | — |
| 658–693 | 36 | 1 | 2 | 1 | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | — |
| 18–42 | 25 | 1 | 2 | 1 | `a_page_step_is_one_viewport_less_the_overlap` | — |
| 329–350 | 22 | 1 | 2 | 4 | `animated_page_turn` | — |
| 90–101 | 12 | 1 | 2 | 1 | `rows` | `impl PageSim` |
| 352–361 | 10 | 1 | 2 | 1 | `page_frame_steps` | — |
| 989–1051 | 63 | 0 | 1 | 0 | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | — |
| 731–784 | 54 | 0 | 1 | 0 | `a_replacement_is_summarised_in_characters` | — |
| 1338–1384 | 47 | 0 | 1 | 2 | `a_block_is_as_tall_as_its_wrapped_lines_paint` | — |
| 1455–1499 | 45 | 0 | 1 | 2 | `a_table_row_answers_with_the_cell_under_the_pointer` | — |
| 613–656 | 44 | 0 | 1 | 0 | `a_match_is_split_into_one_segment_per_visual_row` | — |
| 272–313 | 42 | 0 | 1 | 0 | `a_page_target_lands_inside_the_block_that_contains_it` | — |
| 1501–1542 | 42 | 0 | 1 | 0 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — |
| 1423–1453 | 31 | 0 | 1 | 1 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — |
| 832–859 | 28 | 0 | 1 | 0 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — |
| 932–955 | 24 | 0 | 1 | 0 | `activity_rail_order_keeps_sections_local_and_new_items_stable` | — |
| 957–980 | 24 | 0 | 1 | 0 | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | — |
| 1642–1660 | 19 | 0 | 1 | 1 | `code_block_rounding_is_stable_when_fence_markers_toggle` | — |
| 893–911 | 19 | 0 | 1 | 0 | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | — |
| 913–930 | 18 | 0 | 1 | 0 | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | — |
| 1077–1093 | 17 | 0 | 1 | 0 | `the_visible_source_lines_account_for_wrapping` | — |
| 815–830 | 16 | 0 | 1 | 0 | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | — |
| 861–875 | 15 | 0 | 1 | 0 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — |
| 1053–1067 | 15 | 0 | 1 | 0 | `live_temporary_edits_override_a_persisted_synced_status` | — |
| 1397–1411 | 15 | 0 | 1 | 0 | `pointer_cell` | — |

_Showing 40 of 71 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 832–859 | 28 | 4 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — |
| 464–505 | 42 | 3 | `the_old_line_interpolation_slips_after_the_animation_ends` | — |
| 272–313 | 42 | 3 | `a_page_target_lands_inside_the_block_that_contains_it` | — |
| 1423–1453 | 31 | 3 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — |
| 861–875 | 15 | 3 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — |
| 417–462 | 46 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — |
| 18–42 | 25 | 2 | `a_page_step_is_one_viewport_less_the_overlap` | — |
| 1501–1542 | 42 | 2 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — |
| 507–546 | 40 | 1 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — |
| 227–270 | 44 | 1 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — |
| 1662–1674 | 13 | 1 | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | — |
| 1557–1567 | 11 | 1 | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | — |
| 1676–1686 | 11 | 1 | `match_centred_window_places_the_match_left_of_centre` | — |
| 1622–1631 | 10 | 1 | `code_block_header_controls_are_owned_only_by_opening_fence` | — |
| 1633–1640 | 8 | 1 | `code_block_copy_range_does_not_skip_source_without_opening_newline` | — |
| 1688–1695 | 8 | 1 | `match_centred_window_never_clips_the_front_of_a_long_match` | — |
| 1697–1702 | 6 | 1 | `match_centred_window_clamps_at_the_end_of_the_value` | — |

<a id="f11-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

71 node(s), 29 resolved edge(s). 100 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `page_sim` | 118 | fn | 6 | `five_pages_down_and_five_pages_back_return_to_the_origin`, `every_page_keeps_the_same_overlap`, `a_page_step_is_the_same_distance_however_old_the_frame_is`, `a_page_turn_animates_as_one_decelerating_motion_in_both_directions`, `the_old_line_interpolation_slips_after_the_animation_ends` |
| `page_frame_lags` | 129 | fn | 5 | `five_pages_down_and_five_pages_back_return_to_the_origin`, `every_page_keeps_the_same_overlap`, `a_page_step_is_the_same_distance_however_old_the_frame_is`, `a_page_turn_animates_as_one_decelerating_motion_in_both_directions`, `a_page_up_animates_from_the_reader_onto_the_remembered_position` |
| `pointer_row` | 1386 | fn | 4 | `rows`, `a_page_target_lands_inside_the_block_that_contains_it`, `a_block_is_as_tall_as_its_wrapped_lines_paint`, `drag_selection_resolves_the_closest_row_outside_the_painted_band` |
| `row_bounds` | 1413 | fn | 3 | `rows`, `a_page_target_lands_inside_the_block_that_contains_it`, `drag_selection_resolves_the_closest_row_outside_the_painted_band` |

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 46 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | fn | 3–16 | — | — |
| `a_page_step_is_one_viewport_less_the_overlap` | fn | 18–42 | — | — |
| `offset_at` | method | 69–88 | — | `impl PageSim` |
| `two_page_offsets_are_the_same_only_within_a_sub_pixel` | fn | 315–327 | — | — |
| `find_bar_columns_leave_a_usable_field_width_on_both_rows` | fn | 548–611 | — | — |
| `a_match_is_split_into_one_segment_per_visual_row` | fn | 613–656 | — | — |
| `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | fn | 658–693 | — | — |
| `a_rows_visible_text_never_contains_a_line_ending` | fn | 695–729 | — | — |
| `a_replacement_is_summarised_in_characters` | fn | 731–784 | — | — |
| `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | fn | 799–805 | — | — |
| `rename_normalization_trims_only_outer_unicode_whitespace` | fn | 807–813 | — | — |
| `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | fn | 832–859 | — | — |
| `spellcheck_rebase_drops_ranges_crossed_by_deletion` | fn | 861–875 | — | — |
| `external_save_suggestion_is_cross_platform_safe` | fn | 877–881 | — | — |
| `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | fn | 893–911 | — | — |
| `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | fn | 913–930 | — | — |
| `activity_rail_order_keeps_sections_local_and_new_items_stable` | fn | 932–955 | — | — |
| `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | fn | 957–980 | — | — |
| `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | fn | 982–987 | — | — |
| `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | fn | 989–1051 | — | — |
| `live_temporary_edits_override_a_persisted_synced_status` | fn | 1053–1067 | — | — |
| `document_scrollbar_progress_uses_stable_whole_document_units` | fn | 1069–1075 | — | — |
| `the_visible_source_lines_account_for_wrapping` | fn | 1077–1093 | — | — |
| `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | fn | 1095–1159 | — | — |
| `a_stable_block_height_is_at_least_one_row` | fn | 1161–1171 | — | — |
| `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | fn | 1173–1225 | — | — |
| `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | fn | 1227–1272 | — | — |
| `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | fn | 1274–1336 | — | — |
| `drag_selection_autoscroll_ramps_from_the_viewport_edges` | fn | 1501–1542 | — | — |
| `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | fn | 1544–1549 | — | — |
| `edit_reveal_never_recenters_a_caret_that_is_already_visible` | fn | 1551–1555 | — | — |
| `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | fn | 1557–1567 | — | — |
| `list_prefix_source_positions_map_to_body_visual_column_zero` | fn | 1569–1575 | — | — |
| `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | fn | 1577–1583 | — | — |
| `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | fn | 1585–1593 | — | — |
| `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | fn | 1595–1603 | — | — |
| `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | fn | 1605–1620 | — | — |
| `code_block_header_controls_are_owned_only_by_opening_fence` | fn | 1622–1631 | — | — |
| `code_block_copy_range_does_not_skip_source_without_opening_newline` | fn | 1633–1640 | — | — |
| `code_block_rounding_is_stable_when_fence_markers_toggle` | fn | 1642–1660 | — | — |

</details>

_Showing 40 of 46 — raise `--max-rows` for the rest._

<a id="f11-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 11 | 118–546 | 362 | 20.8% | `page_sim`, `page_frame_lags`, `five_pages_down_and_five_pages_back_return_to_the_origin`, `every_page_keeps_the_same_overlap` |
| 7 | 90–1453 | 164 | 9.4% | `rows`, `page_down`, `a_page_target_lands_inside_the_block_that_contains_it`, `a_block_is_as_tall_as_its_wrapped_lines_paint` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 11 items**

- `page_sim` — 118–127
- `page_frame_lags` — 129–139
- `five_pages_down_and_five_pages_back_return_to_the_origin` — 141–195
- `every_page_keeps_the_same_overlap` — 197–225
- `a_page_step_is_the_same_distance_however_old_the_frame_is` — 227–270
- `animated_page_turn` — 329–350
- `page_frame_steps` — 352–361
- `assert_page_turn_is_one_motion` — 363–415
- `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` — 417–462
- `the_old_line_interpolation_slips_after_the_animation_ends` — 464–505
- `a_page_up_animates_from_the_reader_onto_the_remembered_position` — 507–546

**Cluster 2 — 7 items**

- `rows` — 90–101
- `page_down` — 103–115
- `a_page_target_lands_inside_the_block_that_contains_it` — 272–313
- `a_block_is_as_tall_as_its_wrapped_lines_paint` — 1338–1384
- `pointer_row` — 1386–1395
- `row_bounds` — 1413–1421
- `drag_selection_resolves_the_closest_row_outside_the_painted_band` — 1423–1453

</details>

<a id="f11-docs"></a>

### Documentation coverage

35 / 75 (46.7%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 66 | 31 | 47.0% | 193 |
| method | 5 | 3 | 60.0% | 6 |
| struct | 1 | 1 | 100.0% | 7 |
| impl | 1 | 0 | 0.0% | 0 |
| const | 2 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f11-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f11-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 1–1 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L1 — `super::*`

</details>

<a id="f11-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

237 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 233 are inside tests, 4 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 6 | `assert_eq!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 7 | `assert_eq!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 9 | `assert_eq!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 11 | `assert_eq!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 13 | `assert_eq!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 15 | `assert!` | test | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 27 | `assert!` | test | `a_page_step_is_one_viewport_less_the_overlap` |
| 35 | `assert!` | test | `a_page_step_is_one_viewport_less_the_overlap` |
| 36 | `assert!` | test | `a_page_step_is_one_viewport_less_the_overlap` |
| 40 | `assert_eq!` | test | `a_page_step_is_one_viewport_less_the_overlap` |
| 41 | `assert_eq!` | test | `a_page_step_is_one_viewport_less_the_overlap` |
| 168 | `panic!` | test | `five_pages_down_and_five_pages_back_return_to_the_origin` |
| 170 | `assert!` | test | `five_pages_down_and_five_pages_back_return_to_the_origin` |
| 179 | `assert!` | test | `five_pages_down_and_five_pages_back_return_to_the_origin` |
| 189 | `assert_eq!` | test | `five_pages_down_and_five_pages_back_return_to_the_origin` |
| 190 | `assert!` | test | `five_pages_down_and_five_pages_back_return_to_the_origin` |
| 214 | `panic!` | test | `every_page_keeps_the_same_overlap` |
| 217 | `assert!` | test | `every_page_keeps_the_same_overlap` |
| 253 | `panic!` | test | `a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 254 | `assert!` | test | `a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 266 | `assert!` | test | `a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 289 | `assert_eq!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 290 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 293 | `assert_eq!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 294 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 297 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 298 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 302 | `assert_eq!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 303 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 304 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 312 | `assert!` | test | `a_page_target_lands_inside_the_block_that_contains_it` |
| 323 | `assert!` | test | `two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 324 | `assert!` | test | `two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 326 | `assert!` | test | `two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 383 | `assert!` | production | `assert_page_turn_is_one_motion` |
| 390 | `assert!` | production | `assert_page_turn_is_one_motion` |
| 399 | `assert!` | production | `assert_page_turn_is_one_motion` |
| 407 | `assert!` | production | `assert_page_turn_is_one_motion` |
| 501 | `assert!` | test | `the_old_line_interpolation_slips_after_the_animation_ends` |
| 541 | `assert!` | test | `a_page_up_animates_from_the_reader_onto_the_remembered_position` |

_Showing 40 of 237 — raise `--max-rows` for the rest._

<a id="f11-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 103 | 5.9% |
| Comment | 351 | 20.2% |
| Code | 1284 | 73.9% |
| Total | 1738 | 100% |

- Inside a top-level item (attributes and doc comments included): **1670** (96.1%)
- Outside every top-level item: **68** — 68 blank, 0 comment, 0 code

<a id="f11-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`page_sim` is called from 6 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

2. **The tests are more than half the file** (1445 of 1738 lines, 57 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

3. **Fewer than half of the documentable items are documented** (35 / 75). In a file this size the doc comment is the only thing that survives a move.

4. **46 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

5. **31 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

6. **237 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f11-index"></a>

### Index A–Z

Every item, alphabetically. 76 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `MEASURED_STEP` | const | 1184–1184 | 1 | — | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` |
| `PageSim` | struct | 44–56 | 13 | — | — |
| `STABLE_STEP` | const | 1183–1183 | 1 | — | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` |
| `a_block_is_as_tall_as_its_wrapped_lines_paint` | fn | 1338–1384 | 47 | — | — |
| `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | fn | 1274–1336 | 63 | — | — |
| `a_match_is_split_into_one_segment_per_visual_row` | fn | 613–656 | 44 | — | — |
| `a_page_step_is_one_viewport_less_the_overlap` | fn | 18–42 | 25 | — | — |
| `a_page_step_is_the_same_distance_however_old_the_frame_is` | fn | 227–270 | 44 | — | — |
| `a_page_target_lands_inside_the_block_that_contains_it` | fn | 272–313 | 42 | — | — |
| `a_page_turn_animates_as_one_decelerating_motion_in_both_dir…` | fn | 417–462 | 46 | — | — |
| `a_page_up_animates_from_the_reader_onto_the_remembered_posi…` | fn | 507–546 | 40 | — | — |
| `a_replacement_is_summarised_in_characters` | fn | 731–784 | 54 | — | — |
| `a_rows_visible_text_never_contains_a_line_ending` | fn | 695–729 | 35 | — | — |
| `a_scrollbar_unit_survives_the_round_trip_through_a_block_of…` | fn | 1095–1159 | 65 | — | — |
| `a_stable_block_height_is_at_least_one_row` | fn | 1161–1171 | 11 | — | — |
| `a_table_row_answers_with_the_cell_under_the_pointer` | fn | 1455–1499 | 45 | — | — |
| `activity_rail_order_keeps_sections_local_and_new_items_stab…` | fn | 932–955 | 24 | — | — |
| `activity_rail_order_retains_hidden_plugin_position_during_v…` | fn | 957–980 | 24 | — | — |
| `animated_page_turn` | fn | 329–350 | 22 | — | — |
| `assert_page_turn_is_one_motion` | fn | 363–415 | 53 | — | — |
| `caret_visibility_scroll_delta_only_moves_after_crossing_vie…` | fn | 1544–1549 | 6 | — | — |
| `code_block_copy_range_does_not_skip_source_without_opening_…` | fn | 1633–1640 | 8 | — | — |
| `code_block_header_controls_are_owned_only_by_opening_fence` | fn | 1622–1631 | 10 | — | — |
| `code_block_rounding_is_stable_when_fence_markers_toggle` | fn | 1642–1660 | 19 | — | — |
| `content` | method | 63–67 | 5 | — | `impl PageSim` |
| `document_scrollbar_progress_uses_stable_whole_document_units` | fn | 1069–1075 | 7 | — | — |
| `drag_selection_autoscroll_ramps_from_the_viewport_edges` | fn | 1501–1542 | 42 | — | — |
| `drag_selection_resolves_the_closest_row_outside_the_painted…` | fn | 1423–1453 | 31 | — | — |
| `edit_reveal_never_recenters_a_caret_that_is_already_visible` | fn | 1551–1555 | 5 | — | — |
| `editor_scrollbar_frame_units_never_alternate_authorities_du…` | fn | 1173–1225 | 53 | — | — |
| `editor_scrollbar_frame_units_withhold_a_stale_document_end_…` | fn | 1227–1272 | 46 | — | — |
| `every_page_keeps_the_same_overlap` | fn | 197–225 | 29 | — | — |
| `external_save_suggestion_is_cross_platform_safe` | fn | 877–881 | 5 | — | — |
| `find_bar_columns_leave_a_usable_field_width_on_both_rows` | fn | 548–611 | 64 | — | — |
| `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | fn | 3–16 | 14 | — | — |
| `find_regex_shaded_ranges_cover_the_metacharacters_and_honou…` | fn | 658–693 | 36 | — | — |
| `five_pages_down_and_five_pages_back_return_to_the_origin` | fn | 141–195 | 55 | — | — |
| `impl PageSim` | impl | 58–116 | 59 | — | — |
| `list_prefix_source_positions_map_to_body_visual_column_zero` | fn | 1569–1575 | 7 | — | — |
| `live_temporary_edits_override_a_persisted_synced_status` | fn | 1053–1067 | 15 | — | — |
| `match_centred_window_clamps_at_the_end_of_the_value` | fn | 1697–1702 | 6 | — | — |
| `match_centred_window_is_a_strict_subrange_of_the_value` | fn | 1715–1738 | 24 | — | — |
| `match_centred_window_keeps_the_match_and_spends_the_slack_b…` | fn | 1662–1674 | 13 | — | — |
| `match_centred_window_never_clips_the_front_of_a_long_match` | fn | 1688–1695 | 8 | — | — |
| `match_centred_window_places_the_match_left_of_centre` | fn | 1676–1686 | 11 | — | — |
| `match_centred_window_refuses_degenerate_inputs` | fn | 1704–1713 | 10 | — | — |
| `minimap_wheel_accelerates_and_preserves_native_scroll_direc…` | fn | 982–987 | 6 | — | — |
| `offset_at` | method | 69–88 | 20 | — | `impl PageSim` |
| `page_down` | method | 103–115 | 13 | — | `impl PageSim` |
| `page_frame_lags` | fn | 129–139 | 11 | — | — |
| `page_frame_steps` | fn | 352–361 | 10 | — | — |
| `page_sim` | fn | 118–127 | 10 | — | — |
| `plain_editor_paste_preserves_blank_lines_and_only_normalize…` | fn | 799–805 | 7 | — | — |
| `platform_text_input_prefers_nonempty_editor_selection_over_…` | fn | 1557–1567 | 11 | — | — |
| `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | fn | 893–911 | 19 | — | — |
| `pointer_cell` | fn | 1397–1411 | 15 | — | — |
| `pointer_row` | fn | 1386–1395 | 10 | — | — |
| `read_aloud_highlight_follows_the_plan_and_an_explicitly_acc…` | fn | 989–1051 | 63 | — | — |
| `rename_delete_selection_handles_reverse_selection` | fn | 883–891 | 9 | — | — |
| `rename_double_click_word_range_is_utf8_safe_and_reaches_fir…` | fn | 1577–1583 | 7 | — | — |
| `rename_edit` | fn | 786–797 | 12 | — | — |
| `rename_normalization_trims_only_outer_unicode_whitespace` | fn | 807–813 | 7 | — | — |
| `rename_selection_replacement_is_utf8_safe_and_collapses_to_…` | fn | 815–830 | 16 | — | — |
| `row_bounds` | fn | 1413–1421 | 9 | — | — |
| `rows` | method | 90–101 | 12 | — | `impl PageSim` |
| `selected_character_count_is_utf8_safe_and_normalizes_revers…` | fn | 913–930 | 18 | — | — |
| `spellcheck_rebase_drops_ranges_crossed_by_deletion` | fn | 861–875 | 15 | — | — |
| `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited…` | fn | 832–859 | 28 | — | — |
| `super::*` | use | 1–1 | 1 | — | `super` |
| `the_old_line_interpolation_slips_after_the_animation_ends` | fn | 464–505 | 42 | — | — |
| `the_visible_source_lines_account_for_wrapping` | fn | 1077–1093 | 17 | — | — |
| `top_of` | method | 59–61 | 3 | — | `impl PageSim` |
| `two_page_offsets_are_the_same_only_within_a_sub_pixel` | fn | 315–327 | 13 | — | — |
| `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | fn | 1595–1603 | 9 | — | — |
| `word_range_utf16_matches_the_rename_segmenter_in_field_offs…` | fn | 1585–1593 | 9 | — | — |
| `word_range_utf16_stays_inside_the_field_and_on_its_boundari…` | fn | 1605–1620 | 16 | — | — |

</details>

<a id="f11-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-68-window-module-map.md --title "InkVault — item map of the crates/app/src/ui/window/ module (iteration 68)"
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/tests.rs` -o `crates/app/src/ui/window/tests.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

