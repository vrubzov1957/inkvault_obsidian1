# InkVault — item map of the crates/app/src/ui/window/ module (iteration 69)

Generated from the parsed syntax tree, not by reading the file. Every line number
is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with
the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.

```text
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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
- [File 2 — `crates/app/src/ui/window/chrome_helpers.rs`](#f1)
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
- [File 3 — `crates/app/src/ui/window/editor_page_math.rs`](#f2)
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
- [File 4 — `crates/app/src/ui/window/editor_pointer.rs`](#f3)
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
- [File 5 — `crates/app/src/ui/window/editor_render.rs`](#f4)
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
- [File 6 — `crates/app/src/ui/window/editor_scroll.rs`](#f5)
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
- [File 7 — `crates/app/src/ui/window/editor_shaping.rs`](#f6)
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
- [File 8 — `crates/app/src/ui/window/external_flat.rs`](#f7)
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
- [File 9 — `crates/app/src/ui/window/find_helpers.rs`](#f8)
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
- [File 10 — `crates/app/src/ui/window/fmt.rs`](#f9)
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
- [File 11 — `crates/app/src/ui/window/git.rs`](#f10)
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
- [File 12 — `crates/app/src/ui/window/iteration27_rename_tests.rs`](#f11)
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
- [File 13 — `crates/app/src/ui/window/iteration33_table_layout_tests.rs`](#f12)
  - [Overview](#f12-overview)
  - [Summary by kind](#f12-summary)
  - [Line-range map (top level)](#f12-lines)
  - [Impls](#f12-impls)
  - [Traits](#f12-traits)
  - [Free functions](#f12-fns)
  - [Types](#f12-types)
  - [Struct fields and enum variants](#f12-members)
  - [Modules](#f12-mods)
  - [Constants, statics, type aliases](#f12-consts)
  - [Tests](#f12-tests)
  - [Function metrics](#f12-metrics)
  - [Call graph](#f12-graph)
  - [Extraction clusters](#f12-clusters)
  - [Documentation coverage](#f12-docs)
  - [Visibility surface](#f12-pub)
  - [Imports](#f12-imports)
  - [Unsafe, panics and unwraps](#f12-audit)
  - [Line budget](#f12-budget)
  - [Refactoring recommendations](#f12-recs)
  - [Index A–Z](#f12-index)
  - [How to regenerate](#f12-regen)
- [File 14 — `crates/app/src/ui/window/landing.rs`](#f13)
  - [Overview](#f13-overview)
  - [Summary by kind](#f13-summary)
  - [Line-range map (top level)](#f13-lines)
  - [Impls](#f13-impls)
  - [Traits](#f13-traits)
  - [Free functions](#f13-fns)
  - [Types](#f13-types)
  - [Struct fields and enum variants](#f13-members)
  - [Modules](#f13-mods)
  - [Constants, statics, type aliases](#f13-consts)
  - [Tests](#f13-tests)
  - [Function metrics](#f13-metrics)
  - [Call graph](#f13-graph)
  - [Extraction clusters](#f13-clusters)
  - [Documentation coverage](#f13-docs)
  - [Visibility surface](#f13-pub)
  - [Imports](#f13-imports)
  - [Unsafe, panics and unwraps](#f13-audit)
  - [Line budget](#f13-budget)
  - [Refactoring recommendations](#f13-recs)
  - [Index A–Z](#f13-index)
  - [How to regenerate](#f13-regen)
- [File 15 — `crates/app/src/ui/window/lifecycle_helpers.rs`](#f14)
  - [Overview](#f14-overview)
  - [Summary by kind](#f14-summary)
  - [Line-range map (top level)](#f14-lines)
  - [Impls](#f14-impls)
  - [Traits](#f14-traits)
  - [Free functions](#f14-fns)
  - [Types](#f14-types)
  - [Struct fields and enum variants](#f14-members)
  - [Modules](#f14-mods)
  - [Constants, statics, type aliases](#f14-consts)
  - [Tests](#f14-tests)
  - [Function metrics](#f14-metrics)
  - [Call graph](#f14-graph)
  - [Extraction clusters](#f14-clusters)
  - [Documentation coverage](#f14-docs)
  - [Visibility surface](#f14-pub)
  - [Imports](#f14-imports)
  - [Unsafe, panics and unwraps](#f14-audit)
  - [Line budget](#f14-budget)
  - [Refactoring recommendations](#f14-recs)
  - [Index A–Z](#f14-index)
  - [How to regenerate](#f14-regen)
- [File 16 — `crates/app/src/ui/window/mod.rs`](#f15)
  - [Overview](#f15-overview)
  - [Summary by kind](#f15-summary)
  - [Line-range map (top level)](#f15-lines)
  - [Impls](#f15-impls)
  - [Traits](#f15-traits)
  - [Free functions](#f15-fns)
  - [Types](#f15-types)
  - [Struct fields and enum variants](#f15-members)
  - [Modules](#f15-mods)
  - [Constants, statics, type aliases](#f15-consts)
  - [Tests](#f15-tests)
  - [Function metrics](#f15-metrics)
  - [Call graph](#f15-graph)
  - [Extraction clusters](#f15-clusters)
  - [Documentation coverage](#f15-docs)
  - [Visibility surface](#f15-pub)
  - [Imports](#f15-imports)
  - [Unsafe, panics and unwraps](#f15-audit)
  - [Line budget](#f15-budget)
  - [Refactoring recommendations](#f15-recs)
  - [Index A–Z](#f15-index)
  - [How to regenerate](#f15-regen)
- [File 17 — `crates/app/src/ui/window/plugins.rs`](#f16)
  - [Overview](#f16-overview)
  - [Summary by kind](#f16-summary)
  - [Line-range map (top level)](#f16-lines)
  - [Impls](#f16-impls)
  - [Traits](#f16-traits)
  - [Free functions](#f16-fns)
  - [Types](#f16-types)
  - [Struct fields and enum variants](#f16-members)
  - [Modules](#f16-mods)
  - [Constants, statics, type aliases](#f16-consts)
  - [Tests](#f16-tests)
  - [Function metrics](#f16-metrics)
  - [Call graph](#f16-graph)
  - [Extraction clusters](#f16-clusters)
  - [Documentation coverage](#f16-docs)
  - [Visibility surface](#f16-pub)
  - [Imports](#f16-imports)
  - [Unsafe, panics and unwraps](#f16-audit)
  - [Line budget](#f16-budget)
  - [Refactoring recommendations](#f16-recs)
  - [Index A–Z](#f16-index)
  - [How to regenerate](#f16-regen)
- [File 18 — `crates/app/src/ui/window/read_aloud.rs`](#f17)
  - [Overview](#f17-overview)
  - [Summary by kind](#f17-summary)
  - [Line-range map (top level)](#f17-lines)
  - [Impls](#f17-impls)
  - [Traits](#f17-traits)
  - [Free functions](#f17-fns)
  - [Types](#f17-types)
  - [Struct fields and enum variants](#f17-members)
  - [Modules](#f17-mods)
  - [Constants, statics, type aliases](#f17-consts)
  - [Tests](#f17-tests)
  - [Function metrics](#f17-metrics)
  - [Call graph](#f17-graph)
  - [Extraction clusters](#f17-clusters)
  - [Documentation coverage](#f17-docs)
  - [Visibility surface](#f17-pub)
  - [Imports](#f17-imports)
  - [Unsafe, panics and unwraps](#f17-audit)
  - [Line budget](#f17-budget)
  - [Refactoring recommendations](#f17-recs)
  - [Index A–Z](#f17-index)
  - [How to regenerate](#f17-regen)
- [File 19 — `crates/app/src/ui/window/read_aloud_helpers.rs`](#f18)
  - [Overview](#f18-overview)
  - [Summary by kind](#f18-summary)
  - [Line-range map (top level)](#f18-lines)
  - [Impls](#f18-impls)
  - [Traits](#f18-traits)
  - [Free functions](#f18-fns)
  - [Types](#f18-types)
  - [Struct fields and enum variants](#f18-members)
  - [Modules](#f18-mods)
  - [Constants, statics, type aliases](#f18-consts)
  - [Tests](#f18-tests)
  - [Function metrics](#f18-metrics)
  - [Call graph](#f18-graph)
  - [Extraction clusters](#f18-clusters)
  - [Documentation coverage](#f18-docs)
  - [Visibility surface](#f18-pub)
  - [Imports](#f18-imports)
  - [Unsafe, panics and unwraps](#f18-audit)
  - [Line budget](#f18-budget)
  - [Refactoring recommendations](#f18-recs)
  - [Index A–Z](#f18-index)
  - [How to regenerate](#f18-regen)
- [File 20 — `crates/app/src/ui/window/rename_helpers.rs`](#f19)
  - [Overview](#f19-overview)
  - [Summary by kind](#f19-summary)
  - [Line-range map (top level)](#f19-lines)
  - [Impls](#f19-impls)
  - [Traits](#f19-traits)
  - [Free functions](#f19-fns)
  - [Types](#f19-types)
  - [Struct fields and enum variants](#f19-members)
  - [Modules](#f19-mods)
  - [Constants, statics, type aliases](#f19-consts)
  - [Tests](#f19-tests)
  - [Function metrics](#f19-metrics)
  - [Call graph](#f19-graph)
  - [Extraction clusters](#f19-clusters)
  - [Documentation coverage](#f19-docs)
  - [Visibility surface](#f19-pub)
  - [Imports](#f19-imports)
  - [Unsafe, panics and unwraps](#f19-audit)
  - [Line budget](#f19-budget)
  - [Refactoring recommendations](#f19-recs)
  - [Index A–Z](#f19-index)
  - [How to regenerate](#f19-regen)
- [File 21 — `crates/app/src/ui/window/search_helpers.rs`](#f20)
  - [Overview](#f20-overview)
  - [Summary by kind](#f20-summary)
  - [Line-range map (top level)](#f20-lines)
  - [Impls](#f20-impls)
  - [Traits](#f20-traits)
  - [Free functions](#f20-fns)
  - [Types](#f20-types)
  - [Struct fields and enum variants](#f20-members)
  - [Modules](#f20-mods)
  - [Constants, statics, type aliases](#f20-consts)
  - [Tests](#f20-tests)
  - [Function metrics](#f20-metrics)
  - [Call graph](#f20-graph)
  - [Extraction clusters](#f20-clusters)
  - [Documentation coverage](#f20-docs)
  - [Visibility surface](#f20-pub)
  - [Imports](#f20-imports)
  - [Unsafe, panics and unwraps](#f20-audit)
  - [Line budget](#f20-budget)
  - [Refactoring recommendations](#f20-recs)
  - [Index A–Z](#f20-index)
  - [How to regenerate](#f20-regen)
- [File 22 — `crates/app/src/ui/window/settings.rs`](#f21)
  - [Overview](#f21-overview)
  - [Summary by kind](#f21-summary)
  - [Line-range map (top level)](#f21-lines)
  - [Impls](#f21-impls)
  - [Traits](#f21-traits)
  - [Free functions](#f21-fns)
  - [Types](#f21-types)
  - [Struct fields and enum variants](#f21-members)
  - [Modules](#f21-mods)
  - [Constants, statics, type aliases](#f21-consts)
  - [Tests](#f21-tests)
  - [Function metrics](#f21-metrics)
  - [Call graph](#f21-graph)
  - [Extraction clusters](#f21-clusters)
  - [Documentation coverage](#f21-docs)
  - [Visibility surface](#f21-pub)
  - [Imports](#f21-imports)
  - [Unsafe, panics and unwraps](#f21-audit)
  - [Line budget](#f21-budget)
  - [Refactoring recommendations](#f21-recs)
  - [Index A–Z](#f21-index)
  - [How to regenerate](#f21-regen)
- [File 23 — `crates/app/src/ui/window/table_layout.rs`](#f22)
  - [Overview](#f22-overview)
  - [Summary by kind](#f22-summary)
  - [Line-range map (top level)](#f22-lines)
  - [Impls](#f22-impls)
  - [Traits](#f22-traits)
  - [Free functions](#f22-fns)
  - [Types](#f22-types)
  - [Struct fields and enum variants](#f22-members)
  - [Modules](#f22-mods)
  - [Constants, statics, type aliases](#f22-consts)
  - [Tests](#f22-tests)
  - [Function metrics](#f22-metrics)
  - [Call graph](#f22-graph)
  - [Extraction clusters](#f22-clusters)
  - [Documentation coverage](#f22-docs)
  - [Visibility surface](#f22-pub)
  - [Imports](#f22-imports)
  - [Unsafe, panics and unwraps](#f22-audit)
  - [Line budget](#f22-budget)
  - [Refactoring recommendations](#f22-recs)
  - [Index A–Z](#f22-index)
  - [How to regenerate](#f22-regen)
- [File 24 — `crates/app/src/ui/window/tests.rs`](#f23)
  - [Overview](#f23-overview)
  - [Summary by kind](#f23-summary)
  - [Line-range map (top level)](#f23-lines)
  - [Impls](#f23-impls)
  - [Traits](#f23-traits)
  - [Free functions](#f23-fns)
  - [Types](#f23-types)
  - [Struct fields and enum variants](#f23-members)
  - [Modules](#f23-mods)
  - [Constants, statics, type aliases](#f23-consts)
  - [Tests](#f23-tests)
  - [Function metrics](#f23-metrics)
  - [Call graph](#f23-graph)
  - [Extraction clusters](#f23-clusters)
  - [Documentation coverage](#f23-docs)
  - [Visibility surface](#f23-pub)
  - [Imports](#f23-imports)
  - [Unsafe, panics and unwraps](#f23-audit)
  - [Line budget](#f23-budget)
  - [Refactoring recommendations](#f23-recs)
  - [Index A–Z](#f23-index)
  - [How to regenerate](#f23-regen)
- [File 25 — `crates/app/src/ui/window/text_measure.rs`](#f24)
  - [Overview](#f24-overview)
  - [Summary by kind](#f24-summary)
  - [Line-range map (top level)](#f24-lines)
  - [Impls](#f24-impls)
  - [Traits](#f24-traits)
  - [Free functions](#f24-fns)
  - [Types](#f24-types)
  - [Struct fields and enum variants](#f24-members)
  - [Modules](#f24-mods)
  - [Constants, statics, type aliases](#f24-consts)
  - [Tests](#f24-tests)
  - [Function metrics](#f24-metrics)
  - [Call graph](#f24-graph)
  - [Extraction clusters](#f24-clusters)
  - [Documentation coverage](#f24-docs)
  - [Visibility surface](#f24-pub)
  - [Imports](#f24-imports)
  - [Unsafe, panics and unwraps](#f24-audit)
  - [Line budget](#f24-budget)
  - [Refactoring recommendations](#f24-recs)
  - [Index A–Z](#f24-index)
  - [How to regenerate](#f24-regen)
- [File 26 — `crates/app/src/ui/window/text_utf16.rs`](#f25)
  - [Overview](#f25-overview)
  - [Summary by kind](#f25-summary)
  - [Line-range map (top level)](#f25-lines)
  - [Impls](#f25-impls)
  - [Traits](#f25-traits)
  - [Free functions](#f25-fns)
  - [Types](#f25-types)
  - [Struct fields and enum variants](#f25-members)
  - [Modules](#f25-mods)
  - [Constants, statics, type aliases](#f25-consts)
  - [Tests](#f25-tests)
  - [Function metrics](#f25-metrics)
  - [Call graph](#f25-graph)
  - [Extraction clusters](#f25-clusters)
  - [Documentation coverage](#f25-docs)
  - [Visibility surface](#f25-pub)
  - [Imports](#f25-imports)
  - [Unsafe, panics and unwraps](#f25-audit)
  - [Line budget](#f25-budget)
  - [Refactoring recommendations](#f25-recs)
  - [Index A–Z](#f25-index)
  - [How to regenerate](#f25-regen)
- [File 27 — `crates/app/src/ui/window/ui_scale.rs`](#f26)
  - [Overview](#f26-overview)
  - [Summary by kind](#f26-summary)
  - [Line-range map (top level)](#f26-lines)
  - [Impls](#f26-impls)
  - [Traits](#f26-traits)
  - [Free functions](#f26-fns)
  - [Types](#f26-types)
  - [Struct fields and enum variants](#f26-members)
  - [Modules](#f26-mods)
  - [Constants, statics, type aliases](#f26-consts)
  - [Tests](#f26-tests)
  - [Function metrics](#f26-metrics)
  - [Call graph](#f26-graph)
  - [Extraction clusters](#f26-clusters)
  - [Documentation coverage](#f26-docs)
  - [Visibility surface](#f26-pub)
  - [Imports](#f26-imports)
  - [Unsafe, panics and unwraps](#f26-audit)
  - [Line budget](#f26-budget)
  - [Refactoring recommendations](#f26-recs)
  - [Index A–Z](#f26-index)
  - [How to regenerate](#f26-regen)
- [File 28 — `crates/app/src/ui/window/vault_paths.rs`](#f27)
  - [Overview](#f27-overview)
  - [Summary by kind](#f27-summary)
  - [Line-range map (top level)](#f27-lines)
  - [Impls](#f27-impls)
  - [Traits](#f27-traits)
  - [Free functions](#f27-fns)
  - [Types](#f27-types)
  - [Struct fields and enum variants](#f27-members)
  - [Modules](#f27-mods)
  - [Constants, statics, type aliases](#f27-consts)
  - [Tests](#f27-tests)
  - [Function metrics](#f27-metrics)
  - [Call graph](#f27-graph)
  - [Extraction clusters](#f27-clusters)
  - [Documentation coverage](#f27-docs)
  - [Visibility surface](#f27-pub)
  - [Imports](#f27-imports)
  - [Unsafe, panics and unwraps](#f27-audit)
  - [Line budget](#f27-budget)
  - [Refactoring recommendations](#f27-recs)
  - [Index A–Z](#f27-index)
  - [How to regenerate](#f27-regen)

<a id="files"></a>

## Files

| File | Lines | Top items | Items | Fns | Tests | Non-private | Commit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `crates/app/src/ui/window/caption.rs` | 118 | 9 | 9 | 4 | 0 | 4 | `a36b80c` |
| `crates/app/src/ui/window/chrome_helpers.rs` | 255 | 20 | 21 | 15 | 0 | 15 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/editor_page_math.rs` | 220 | 14 | 15 | 8 | 0 | 9 | `a36b80c` |
| `crates/app/src/ui/window/editor_pointer.rs` | 206 | 15 | 15 | 10 | 0 | 10 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/editor_render.rs` | 1368 | 11 | 11 | 6 | 0 | 6 | `a36b80c` |
| `crates/app/src/ui/window/editor_scroll.rs` | 281 | 17 | 17 | 12 | 0 | 12 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/editor_shaping.rs` | 229 | 13 | 13 | 8 | 0 | 8 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/external_flat.rs` | 218 | 14 | 14 | 9 | 0 | 9 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/find_helpers.rs` | 198 | 10 | 10 | 5 | 0 | 5 | `a36b80c` |
| `crates/app/src/ui/window/fmt.rs` | 127 | 12 | 13 | 7 | 0 | 7 | `a36b80c` |
| `crates/app/src/ui/window/git.rs` | 1967 | 6 | 36 | 30 | 0 | 16 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/iteration27_rename_tests.rs` | 451 | 23 | 23 | 21 | 21 | 0 | `a36b80c` |
| `crates/app/src/ui/window/iteration33_table_layout_tests.rs` | 164 | 9 | 9 | 8 | 6 | 0 | `a36b80c` |
| `crates/app/src/ui/window/landing.rs` | 678 | 9 | 23 | 14 | 0 | 4 | `a36b80c` |
| `crates/app/src/ui/window/lifecycle_helpers.rs` | 237 | 9 | 9 | 4 | 0 | 4 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/mod.rs` | 26599 | 279 | 881 | 603 | 3 | 5 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/plugins.rs` | 872 | 6 | 16 | 10 | 0 | 7 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/read_aloud.rs` | 2753 | 6 | 83 | 76 | 0 | 31 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/read_aloud_helpers.rs` | 59 | 8 | 8 | 3 | 0 | 3 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/rename_helpers.rs` | 149 | 17 | 17 | 12 | 0 | 12 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/search_helpers.rs` | 209 | 16 | 16 | 11 | 0 | 11 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/settings.rs` | 2404 | 11 | 50 | 40 | 0 | 3 | `a36b80c` |
| `crates/app/src/ui/window/table_layout.rs` | 142 | 8 | 8 | 3 | 0 | 3 | `a36b80c` |
| `crates/app/src/ui/window/tests.rs` | 1738 | 69 | 76 | 71 | 57 | 0 | `a36b80c` |
| `crates/app/src/ui/window/text_measure.rs` | 299 | 11 | 12 | 7 | 0 | 6 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/text_utf16.rs` | 208 | 18 | 18 | 13 | 0 | 13 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/ui_scale.rs` | 35 | 9 | 9 | 4 | 0 | 4 | `a36b80c` (dirty) |
| `crates/app/src/ui/window/vault_paths.rs` | 59 | 10 | 10 | 5 | 0 | 5 | `a36b80c` (dirty) |

<a id="aggregate"></a>

## Aggregate

| Kind | Count | Lines |
| --- | ---: | ---: |
| fn | 242 | 6583 |
| method | 777 | 32530 |
| struct | 60 | 935 |
| enum | 17 | 158 |
| type alias | 2 | 14 |
| impl | 19 | 31432 |
| trait impl | 9 | 1902 |
| const | 135 | 445 |
| mod | 27 | 30 |
| use | 56 | 200 |
| module attr | 98 | 98 |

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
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
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

## File 2 — `crates/app/src/ui/window/chrome_helpers.rs`

<a id="f1-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 255 |
| Bytes | 9209 (9.0 KiB) |
| Top-level items | 20 |
| Items (nested included) | 21 |
| Functions & methods | 15 |
| Free functions | 15 — 15 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 6 / 16 (37.5%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 2 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `reordered_activity_rail_preference` — 48 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f1-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 15 | 234 | 91.8% |
| const | 1 | 1 | 0.4% |
| use | 1 | 1 | 0.4% |
| module attr | 4 | 4 | 1.6% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 15 — `&self` 0, `&mut self` 0, `self` 0, no receiver 15, `async` 0
- **Visibility**: 0 `pub`, 15 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 6 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 6 / 16 (37.5%) of documentable items

<a id="f1-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use chrome_helpers::*… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–25          18  fn            pub(super)   split_activity_rail_plugins                                      
    27–41          15  fn            pub(super)   rail_section_divider                                             
    43–58          16  fn            pub(super)   loading_spinner_glyph                                            
    60–62           3  fn            pub(super)   activity_rail_plugin_key                                         
    64–80          17  fn            pub(super)   ordered_visible_activity_rail_keys                               
    82–129         48  fn            pub(super)   reordered_activity_rail_preference                               
   131–133          3  fn            pub(super)   minimap_wheel_scroll_distance                                    
   135–145         11  fn            pub(super)   tree_label_color                                                 
   147–173         27  fn            pub(super)   tab_ground                                                       
   175–186         12  fn            pub(super)   tab_label_color_name                                             
   188–222         35  fn            pub(super)   selection_highlight_halves                                       
   224–230          7  fn            pub(super)   unix_now_ms                                                      
   232–241         10  fn            pub(super)   next_git_auto_commit_interval                                    
   243–251          9  fn            pub(super)   git_history_date_label                                           
   253–255          3  fn            pub(super)   git_history_day_label                                            
```

<a id="f1-impls"></a>

### Impls

_No impl blocks._

<a id="f1-traits"></a>

### Traits

_No trait definitions._

<a id="f1-fns"></a>

### Free functions

15 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–25 | 18 | pub(super) | 1 | 1 | `split_activity_rail_plugins` | Split the plugin mode entries into the ones the rail shows inline and the ones behind the |
| 27–41 | 15 | pub(super) | 0 | 0 | `rail_section_divider` | The vertical rule that separates one run of rail controls from the next. |
| 43–58 | 16 | pub(super) | 0 | 2 | `loading_spinner_glyph` | The busy glyph to draw right now. |
| 60–62 | 3 | pub(super) | 0 | 0 | `activity_rail_plugin_key` | — |
| 64–80 | 17 | pub(super) | 4 | 2 | `ordered_visible_activity_rail_keys` | — |
| 82–129 | 48 | pub(super) | 6 | 2 | `reordered_activity_rail_preference` | — |
| 131–133 | 3 | pub(super) | 0 | 0 | `minimap_wheel_scroll_distance` | — |
| 135–145 | 11 | pub(super) | 7 | 1 | `tree_label_color` | — |
| 147–173 | 27 | pub(super) | 2 | 2 | `tab_ground` | The ground of one tab: the theme's own active or inactive surface, tinted by the tab's colour |
| 175–186 | 12 | pub(super) | 7 | 1 | `tab_label_color_name` | The name a notice gives one label colour, so the confirmation says which swatch landed. |
| 188–222 | 35 | pub(super) | 2 | 2 | `selection_highlight_halves` | Where a single-line field's selection highlight falls when its text is split at the caret. |
| 224–230 | 7 | pub(super) | 0 | 2 | `unix_now_ms` | — |
| 232–241 | 10 | pub(super) | 6 | 1 | `next_git_auto_commit_interval` | — |
| 243–251 | 9 | pub(super) | 1 | 2 | `git_history_date_label` | — |
| 253–255 | 3 | pub(super) | 0 | 0 | `git_history_day_label` | — |

<a id="f1-types"></a>

### Types

_No type definitions._

<a id="f1-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f1-mods"></a>

### Modules

_No modules._

<a id="f1-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 51–51 | — | const | `GLYPHS` | `const GLYPHS: [&str; 4]` | — |

<a id="f1-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f1-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 82–129 | 48 | pub(super) | — | 6 | 2 | `reordered_activity_rail_preference` | — |
| 188–222 | 35 | pub(super) | — | 2 | 2 | `selection_highlight_halves` | — |
| 147–173 | 27 | pub(super) | — | 2 | 2 | `tab_ground` | — |
| 8–25 | 18 | pub(super) | — | 1 | 1 | `split_activity_rail_plugins` | — |
| 64–80 | 17 | pub(super) | — | 4 | 2 | `ordered_visible_activity_rail_keys` | — |
| 43–58 | 16 | pub(super) | — | 0 | 2 | `loading_spinner_glyph` | — |
| 27–41 | 15 | pub(super) | — | 0 | 0 | `rail_section_divider` | — |
| 175–186 | 12 | pub(super) | — | 7 | 1 | `tab_label_color_name` | — |
| 135–145 | 11 | pub(super) | — | 7 | 1 | `tree_label_color` | — |
| 232–241 | 10 | pub(super) | — | 6 | 1 | `next_git_auto_commit_interval` | — |
| 243–251 | 9 | pub(super) | — | 1 | 2 | `git_history_date_label` | — |
| 224–230 | 7 | pub(super) | — | 0 | 2 | `unix_now_ms` | — |
| 60–62 | 3 | pub(super) | — | 0 | 0 | `activity_rail_plugin_key` | — |
| 131–133 | 3 | pub(super) | — | 0 | 0 | `minimap_wheel_scroll_distance` | — |
| 253–255 | 3 | pub(super) | — | 0 | 0 | `git_history_day_label` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 82–129 | 48 | 2 | 6 | `reordered_activity_rail_preference` | — |
| 188–222 | 35 | 2 | 2 | `selection_highlight_halves` | — |
| 147–173 | 27 | 2 | 2 | `tab_ground` | — |
| 64–80 | 17 | 2 | 4 | `ordered_visible_activity_rail_keys` | — |
| 43–58 | 16 | 2 | 0 | `loading_spinner_glyph` | — |
| 243–251 | 9 | 2 | 1 | `git_history_date_label` | — |
| 224–230 | 7 | 2 | 0 | `unix_now_ms` | — |
| 8–25 | 18 | 1 | 1 | `split_activity_rail_plugins` | — |
| 175–186 | 12 | 1 | 7 | `tab_label_color_name` | — |
| 135–145 | 11 | 1 | 7 | `tree_label_color` | — |
| 232–241 | 10 | 1 | 6 | `next_git_auto_commit_interval` | — |
| 27–41 | 15 | 0 | 0 | `rail_section_divider` | — |
| 60–62 | 3 | 0 | 0 | `activity_rail_plugin_key` | — |
| 131–133 | 3 | 0 | 0 | `minimap_wheel_scroll_distance` | — |
| 253–255 | 3 | 0 | 0 | `git_history_day_label` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 175–186 | 12 | 7 | 8 | 1 | `tab_label_color_name` | — |
| 135–145 | 11 | 7 | 8 | 1 | `tree_label_color` | — |
| 82–129 | 48 | 6 | 7 | 2 | `reordered_activity_rail_preference` | — |
| 232–241 | 10 | 6 | 7 | 1 | `next_git_auto_commit_interval` | — |
| 64–80 | 17 | 4 | 5 | 2 | `ordered_visible_activity_rail_keys` | — |
| 188–222 | 35 | 2 | 3 | 2 | `selection_highlight_halves` | — |
| 147–173 | 27 | 2 | 3 | 2 | `tab_ground` | — |
| 8–25 | 18 | 1 | 2 | 1 | `split_activity_rail_plugins` | — |
| 243–251 | 9 | 1 | 2 | 2 | `git_history_date_label` | — |
| 43–58 | 16 | 0 | 1 | 2 | `loading_spinner_glyph` | — |
| 27–41 | 15 | 0 | 1 | 0 | `rail_section_divider` | — |
| 224–230 | 7 | 0 | 1 | 2 | `unix_now_ms` | — |
| 60–62 | 3 | 0 | 1 | 0 | `activity_rail_plugin_key` | — |
| 131–133 | 3 | 0 | 1 | 0 | `minimap_wheel_scroll_distance` | — |
| 253–255 | 3 | 0 | 1 | 0 | `git_history_day_label` | — |

<a id="f1-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

15 node(s), 2 resolved edge(s). 42 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 11 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `split_activity_rail_plugins` | fn | 8–25 | pub(super) | — |
| `rail_section_divider` | fn | 27–41 | pub(super) | — |
| `loading_spinner_glyph` | fn | 43–58 | pub(super) | — |
| `activity_rail_plugin_key` | fn | 60–62 | pub(super) | — |
| `minimap_wheel_scroll_distance` | fn | 131–133 | pub(super) | — |
| `tab_label_color_name` | fn | 175–186 | pub(super) | — |
| `selection_highlight_halves` | fn | 188–222 | pub(super) | — |
| `unix_now_ms` | fn | 224–230 | pub(super) | — |
| `next_git_auto_commit_interval` | fn | 232–241 | pub(super) | — |
| `git_history_date_label` | fn | 243–251 | pub(super) | — |
| `git_history_day_label` | fn | 253–255 | pub(super) | — |

</details>

<a id="f1-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f1-docs"></a>

### Documentation coverage

6 / 16 (37.5%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 15 | 6 | 40.0% | 38 |
| const | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 9 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 60–62 | pub(super) | fn | `activity_rail_plugin_key` | — |
| 64–80 | pub(super) | fn | `ordered_visible_activity_rail_keys` | — |
| 82–129 | pub(super) | fn | `reordered_activity_rail_preference` | — |
| 131–133 | pub(super) | fn | `minimap_wheel_scroll_distance` | — |
| 135–145 | pub(super) | fn | `tree_label_color` | — |
| 224–230 | pub(super) | fn | `unix_now_ms` | — |
| 232–241 | pub(super) | fn | `next_git_auto_commit_interval` | — |
| 243–251 | pub(super) | fn | `git_history_date_label` | — |
| 253–255 | pub(super) | fn | `git_history_day_label` | — |

<a id="f1-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–25 | pub(super) | fn | `split_activity_rail_plugins` | `pub(super) fn split_activity_rail_plugins(commands: Vec<ActivityRailPluginEntry>) -> (Vec<ActivityRailPluginEntry>, Vec…` |
| 27–41 | pub(super) | fn | `rail_section_divider` | `pub(super) fn rail_section_divider() -> gpui::Div` |
| 43–58 | pub(super) | fn | `loading_spinner_glyph` | `pub(super) fn loading_spinner_glyph() -> &'static str` |
| 60–62 | pub(super) | fn | `activity_rail_plugin_key` | `pub(super) fn activity_rail_plugin_key(plugin_id: &str, command_id: &str) -> String` |
| 64–80 | pub(super) | fn | `ordered_visible_activity_rail_keys` | `pub(super) fn ordered_visible_activity_rail_keys(visible: Vec<String>, preferred: &[String]) -> Vec<String>` |
| 82–129 | pub(super) | fn | `reordered_activity_rail_preference` | `pub(super) fn reordered_activity_rail_preference(visible: Vec<String>, preferred: &[String], source: &str, target: &str…` |
| 131–133 | pub(super) | fn | `minimap_wheel_scroll_distance` | `pub(super) fn minimap_wheel_scroll_distance(delta_y: f32) -> f32` |
| 135–145 | pub(super) | fn | `tree_label_color` | `pub(super) fn tree_label_color(color: TreeLabelColor) -> Rgba` |
| 147–173 | pub(super) | fn | `tab_ground` | `pub(super) fn tab_ground(active: bool, color: Option<TreeLabelColor>) -> Rgba` |
| 175–186 | pub(super) | fn | `tab_label_color_name` | `pub(super) fn tab_label_color_name(color: TreeLabelColor) -> &'static str` |
| 188–222 | pub(super) | fn | `selection_highlight_halves` | `pub(super) fn selection_highlight_halves(caret_byte: usize, selection_start_byte: usize, selection_end_byte: usize, rev…` |
| 224–230 | pub(super) | fn | `unix_now_ms` | `pub(super) fn unix_now_ms() -> i64` |
| 232–241 | pub(super) | fn | `next_git_auto_commit_interval` | `pub(super) fn next_git_auto_commit_interval(minutes: u32) -> u32` |
| 243–251 | pub(super) | fn | `git_history_date_label` | `pub(super) fn git_history_date_label(value: &str) -> String` |
| 253–255 | pub(super) | fn | `git_history_day_label` | `pub(super) fn git_history_day_label(value: &str) -> String` |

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

2 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 2 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 207 | `debug_assert_eq!` | production | `selection_highlight_halves` |
| 216 | `debug_assert_eq!` | production | `selection_highlight_halves` |

<a id="f1-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 18 | 7.1% |
| Comment | 45 | 17.6% |
| Code | 192 | 75.3% |
| Total | 255 | 100% |

- Inside a top-level item (attributes and doc comments included): **239** (93.7%)
- Outside every top-level item: **16** — 16 blank, 0 comment, 0 code

<a id="f1-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **9 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f1-docs)

3. **2 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f1-index"></a>

### Index A–Z

Every item, alphabetically. 21 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use chrome_helper…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use chrome_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `GLYPHS` | const | 51–51 | 1 | — | `loading_spinner_glyph` |
| `activity_rail_plugin_key` | fn | 60–62 | 3 | pub(super) | — |
| `git_history_date_label` | fn | 243–251 | 9 | pub(super) | — |
| `git_history_day_label` | fn | 253–255 | 3 | pub(super) | — |
| `loading_spinner_glyph` | fn | 43–58 | 16 | pub(super) | — |
| `minimap_wheel_scroll_distance` | fn | 131–133 | 3 | pub(super) | — |
| `next_git_auto_commit_interval` | fn | 232–241 | 10 | pub(super) | — |
| `ordered_visible_activity_rail_keys` | fn | 64–80 | 17 | pub(super) | — |
| `rail_section_divider` | fn | 27–41 | 15 | pub(super) | — |
| `reordered_activity_rail_preference` | fn | 82–129 | 48 | pub(super) | — |
| `selection_highlight_halves` | fn | 188–222 | 35 | pub(super) | — |
| `split_activity_rail_plugins` | fn | 8–25 | 18 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `tab_ground` | fn | 147–173 | 27 | pub(super) | — |
| `tab_label_color_name` | fn | 175–186 | 12 | pub(super) | — |
| `tree_label_color` | fn | 135–145 | 11 | pub(super) | — |
| `unix_now_ms` | fn | 224–230 | 7 | pub(super) | — |

</details>

<a id="f1-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/chrome_helpers.rs` -o `crates/app/src/ui/window/chrome_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f2"></a>

## File 3 — `crates/app/src/ui/window/editor_page_math.rs`

<a id="f2-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `editor_page_offset_for_y` — 82 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `EditorPagePath` | struct | 148–171 | 24 | 10.9% | 3 members |
| `impl EditorPagePath` | impl | 173–182 | 10 | 4.5% | 1 items |

<a id="f2-summary"></a>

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

<a id="f2-lines"></a>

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
   173–182         10  impl          —            impl EditorPagePath                                              → [impl](#f2-at-173)
   184–196         13  fn            pub(super)   editor_page_down_path                                            
   198–212         15  fn            pub(super)   editor_page_up_path                                              
   214–220          7  fn            pub(super)   editor_list_offsets_match                                        
```

<a id="f2-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl EditorPagePath`](#f2-at-173) | impl | 173–182 | 10 | 4.5% | 1 | 1 |

<a id="f2-at-173"></a>

#### `impl EditorPagePath` — lines 173–182 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 174–181 | 8 | pub(super) | self | 0 | 0 | `at` | The offset one frame of the turn lands on, `eased` being the curve's progress in `0.0..=1.0`. |

<a id="f2-traits"></a>

### Traits

_No trait definitions._

<a id="f2-fns"></a>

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

<a id="f2-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 148–171 | 24 | pub(super) | struct | `EditorPagePath` | 3 | Clone, Copy, Debug | The straight line a page turn travels, named as one scalar offset into one item. |

<a id="f2-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `EditorPagePath` struct | field | `anchor` | `usize` | 165 | — | The item the whole path is expressed in. Its top is at or above both `from` and `to`. |
| `EditorPagePath` struct | field | `from` | `f32` | 167 | — | The offset into `anchor` the turn starts at, in pixels. |
| `EditorPagePath` struct | field | `to` | `f32` | 169 | — | The offset into `anchor` the turn arrives at, in pixels. |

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

<a id="f2-graph"></a>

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

<a id="f2-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f2-docs"></a>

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

<a id="f2-pub"></a>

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
| Blank | 13 | 5.9% |
| Comment | 106 | 48.2% |
| Code | 101 | 45.9% |
| Total | 220 | 100% |

- Inside a top-level item (attributes and doc comments included): **210** (95.5%)
- Outside every top-level item: **10** — 10 blank, 0 comment, 0 code

<a id="f2-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f2-index"></a>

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

<a id="f2-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f3"></a>

## File 4 — `crates/app/src/ui/window/editor_pointer.rs`

<a id="f3-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 206 |
| Bytes | 8167 (8.0 KiB) |
| Top-level items | 15 |
| Items (nested included) | 15 |
| Functions & methods | 10 |
| Free functions | 10 — 10 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 7 / 10 (70.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `source_offset_for_pointer` — 31 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f3-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 10 | 190 | 92.2% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 1.9% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 10 — `&self` 0, `&mut self` 0, `self` 0, no receiver 10, `async` 0
- **Visibility**: 0 `pub`, 10 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 7 / 10 (70.0%) of documentable items

<a id="f3-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use editor_pointer::*… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–19          12  fn            pub(super)   editor_pointer_row_for_point                                     
    21–38          18  fn            pub(super)   spelling_block_height                                            
    40–55          16  fn            pub(super)   editor_offset_for_pointer                                        
    57–78          22  fn            pub(super)   source_offset_for_pointer_row                                    
    80–103         24  fn            pub(super)   pointer_cell_for_point                                           
   105–121         17  fn            pub(super)   pointer_cell_horizontal_distance                                 
   123–144         22  fn            pub(super)   editor_pointer_row_for_selection                                 
   146–160         15  fn            pub(super)   pointer_row_vertical_distance                                    
   162–192         31  fn            pub(super)   source_offset_for_pointer                                        
   194–206         13  fn            pub(super)   editor_body_layout_local_byte                                    
```

<a id="f3-impls"></a>

### Impls

_No impl blocks._

<a id="f3-traits"></a>

### Traits

_No trait definitions._

<a id="f3-fns"></a>

### Free functions

10 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–19 | 12 | pub(super) | 0 | 2 | `editor_pointer_row_for_point` | — |
| 21–38 | 18 | pub(super) | 1 | 1 | `spelling_block_height` | The extra height the editor context menu needs for its spelling block. |
| 40–55 | 16 | pub(super) | 0 | 0 | `editor_offset_for_pointer` | The source offset under `point`, resolved from the rows painted during prepaint. |
| 57–78 | 22 | pub(super) | 1 | 1 | `source_offset_for_pointer_row` | The source offset under `point` inside one captured row, resolving a rendered table cell first. |
| 80–103 | 24 | pub(super) | 0 | 4 | `pointer_cell_for_point` | Which cell of a rendered Markdown table row answers for `point`. |
| 105–121 | 17 | pub(super) | 2 | 3 | `pointer_cell_horizontal_distance` | How far `point` is outside one cell, horizontally. Zero when the point is within the cell's |
| 123–144 | 22 | pub(super) | 1 | 3 | `editor_pointer_row_for_selection` | Resolve the row a drag-selection should extend to. |
| 146–160 | 15 | pub(super) | 2 | 3 | `pointer_row_vertical_distance` | — |
| 162–192 | 31 | pub(super) | 3 | 3 | `source_offset_for_pointer` | — |
| 194–206 | 13 | pub(super) | 0 | 0 | `editor_body_layout_local_byte` | Convert a visible-text byte into the byte space of the shaped body layout. Markdown list/task |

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
| 162–192 | 31 | pub(super) | — | 3 | 3 | `source_offset_for_pointer` | — |
| 80–103 | 24 | pub(super) | — | 0 | 4 | `pointer_cell_for_point` | — |
| 57–78 | 22 | pub(super) | — | 1 | 1 | `source_offset_for_pointer_row` | — |
| 123–144 | 22 | pub(super) | — | 1 | 3 | `editor_pointer_row_for_selection` | — |
| 21–38 | 18 | pub(super) | — | 1 | 1 | `spelling_block_height` | — |
| 105–121 | 17 | pub(super) | — | 2 | 3 | `pointer_cell_horizontal_distance` | — |
| 40–55 | 16 | pub(super) | — | 0 | 0 | `editor_offset_for_pointer` | — |
| 146–160 | 15 | pub(super) | — | 2 | 3 | `pointer_row_vertical_distance` | — |
| 194–206 | 13 | pub(super) | — | 0 | 0 | `editor_body_layout_local_byte` | — |
| 8–19 | 12 | pub(super) | — | 0 | 2 | `editor_pointer_row_for_point` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 80–103 | 24 | 4 | 0 | `pointer_cell_for_point` | — |
| 162–192 | 31 | 3 | 3 | `source_offset_for_pointer` | — |
| 123–144 | 22 | 3 | 1 | `editor_pointer_row_for_selection` | — |
| 105–121 | 17 | 3 | 2 | `pointer_cell_horizontal_distance` | — |
| 146–160 | 15 | 3 | 2 | `pointer_row_vertical_distance` | — |
| 8–19 | 12 | 2 | 0 | `editor_pointer_row_for_point` | — |
| 57–78 | 22 | 1 | 1 | `source_offset_for_pointer_row` | — |
| 21–38 | 18 | 1 | 1 | `spelling_block_height` | — |
| 40–55 | 16 | 0 | 0 | `editor_offset_for_pointer` | — |
| 194–206 | 13 | 0 | 0 | `editor_body_layout_local_byte` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 162–192 | 31 | 3 | 4 | 3 | `source_offset_for_pointer` | — |
| 105–121 | 17 | 2 | 3 | 3 | `pointer_cell_horizontal_distance` | — |
| 146–160 | 15 | 2 | 3 | 3 | `pointer_row_vertical_distance` | — |
| 123–144 | 22 | 1 | 2 | 3 | `editor_pointer_row_for_selection` | — |
| 57–78 | 22 | 1 | 2 | 1 | `source_offset_for_pointer_row` | — |
| 21–38 | 18 | 1 | 2 | 1 | `spelling_block_height` | — |
| 80–103 | 24 | 0 | 1 | 4 | `pointer_cell_for_point` | — |
| 40–55 | 16 | 0 | 1 | 0 | `editor_offset_for_pointer` | — |
| 194–206 | 13 | 0 | 1 | 0 | `editor_body_layout_local_byte` | — |
| 8–19 | 12 | 0 | 1 | 2 | `editor_pointer_row_for_point` | — |

<a id="f3-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

10 node(s), 7 resolved edge(s). 42 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 2 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `spelling_block_height` | fn | 21–38 | pub(super) | — |
| `editor_body_layout_local_byte` | fn | 194–206 | pub(super) | — |

</details>

<a id="f3-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 8 | 8–192 | 159 | 77.2% | `editor_pointer_row_for_point`, `editor_offset_for_pointer`, `source_offset_for_pointer_row`, `pointer_cell_for_point` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 8 items**

- `editor_pointer_row_for_point` — 8–19
- `editor_offset_for_pointer` — 40–55
- `source_offset_for_pointer_row` — 57–78
- `pointer_cell_for_point` — 80–103
- `pointer_cell_horizontal_distance` — 105–121
- `editor_pointer_row_for_selection` — 123–144
- `pointer_row_vertical_distance` — 146–160
- `source_offset_for_pointer` — 162–192

</details>

<a id="f3-docs"></a>

### Documentation coverage

7 / 10 (70.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 10 | 7 | 70.0% | 49 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–19 | pub(super) | fn | `editor_pointer_row_for_point` | — |
| 146–160 | pub(super) | fn | `pointer_row_vertical_distance` | — |
| 162–192 | pub(super) | fn | `source_offset_for_pointer` | — |

<a id="f3-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–19 | pub(super) | fn | `editor_pointer_row_for_point` | `pub(super) fn editor_pointer_row_for_point(rows: &[EditorPointerRowLayout], point: Point<Pixels>) -> Option<EditorPoint…` |
| 21–38 | pub(super) | fn | `spelling_block_height` | `pub(super) fn spelling_block_height(menu: &ContextMenuState) -> f32` |
| 40–55 | pub(super) | fn | `editor_offset_for_pointer` | `pub(super) fn editor_offset_for_pointer(rows: &[EditorPointerRowLayout], map: &DisplayMap, point: Point<Pixels>) -> Opt…` |
| 57–78 | pub(super) | fn | `source_offset_for_pointer_row` | `pub(super) fn source_offset_for_pointer_row(block: &VisualBlock, row: &EditorPointerRowLayout, point: Point<Pixels>) ->…` |
| 80–103 | pub(super) | fn | `pointer_cell_for_point` | `pub(super) fn pointer_cell_for_point(cells: &[EditorPointerCellLayout], point: Point<Pixels>) -> Option<&EditorPointerC…` |
| 105–121 | pub(super) | fn | `pointer_cell_horizontal_distance` | `pub(super) fn pointer_cell_horizontal_distance(cell: &EditorPointerCellLayout, point: Point<Pixels>) -> f32` |
| 123–144 | pub(super) | fn | `editor_pointer_row_for_selection` | `pub(super) fn editor_pointer_row_for_selection(rows: &[EditorPointerRowLayout], point: Point<Pixels>) -> Option<EditorP…` |
| 146–160 | pub(super) | fn | `pointer_row_vertical_distance` | `pub(super) fn pointer_row_vertical_distance(row: &EditorPointerRowLayout, point: Point<Pixels>) -> f32` |
| 162–192 | pub(super) | fn | `source_offset_for_pointer` | `pub(super) fn source_offset_for_pointer(block: &VisualBlock, layout: Option<&EditorTextLayout>, visible_offset: usize,…` |
| 194–206 | pub(super) | fn | `editor_body_layout_local_byte` | `pub(super) fn editor_body_layout_local_byte(visible_byte: usize, visible_offset: usize, layout_len: usize) -> usize` |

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
| Blank | 11 | 5.3% |
| Comment | 53 | 25.7% |
| Code | 142 | 68.9% |
| Total | 206 | 100% |

- Inside a top-level item (attributes and doc comments included): **195** (94.7%)
- Outside every top-level item: **11** — 11 blank, 0 comment, 0 code

<a id="f3-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f3-docs)

<a id="f3-index"></a>

### Index A–Z

Every item, alphabetically. 15 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use editor_pointe…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use editor_pointer`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `editor_body_layout_local_byte` | fn | 194–206 | 13 | pub(super) | — |
| `editor_offset_for_pointer` | fn | 40–55 | 16 | pub(super) | — |
| `editor_pointer_row_for_point` | fn | 8–19 | 12 | pub(super) | — |
| `editor_pointer_row_for_selection` | fn | 123–144 | 22 | pub(super) | — |
| `pointer_cell_for_point` | fn | 80–103 | 24 | pub(super) | — |
| `pointer_cell_horizontal_distance` | fn | 105–121 | 17 | pub(super) | — |
| `pointer_row_vertical_distance` | fn | 146–160 | 15 | pub(super) | — |
| `source_offset_for_pointer` | fn | 162–192 | 31 | pub(super) | — |
| `source_offset_for_pointer_row` | fn | 57–78 | 22 | pub(super) | — |
| `spelling_block_height` | fn | 21–38 | 18 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f3-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/editor_pointer.rs` -o `crates/app/src/ui/window/editor_pointer.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f4"></a>

## File 5 — `crates/app/src/ui/window/editor_render.rs`

<a id="f4-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `render_editor_block` — 937 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f4-summary"></a>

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

<a id="f4-lines"></a>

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

<a id="f4-impls"></a>

### Impls

_No impl blocks._

<a id="f4-traits"></a>

### Traits

_No trait definitions._

<a id="f4-fns"></a>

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

_No constants, statics or type aliases._

<a id="f4-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f4-metrics"></a>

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

<a id="f4-graph"></a>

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

<a id="f4-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f4-docs"></a>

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

<a id="f4-pub"></a>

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
| Blank | 17 | 1.2% |
| Comment | 106 | 7.7% |
| Code | 1245 | 91.0% |
| Total | 1368 | 100% |

- Inside a top-level item (attributes and doc comments included): **1361** (99.5%)
- Outside every top-level item: **7** — 7 blank, 0 comment, 0 code

<a id="f4-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`render_editor_block` is 937 lines** (432–1368) with 86 branches. Long and branchy: the body is doing several jobs at once.

2. **`render_inline_title_block` is 285 lines** (146–430) with 13 branches. Long and branchy: the body is doing several jobs at once.

3. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

4. **6 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f4-docs)

5. **`render_editor_block` nests 16 deep** (432–1368). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

6. **`render_inline_title_block` nests 9 deep** (146–430). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

7. **`render_editor_block` has 86 branches** (432–1368). The number of paths through it is what a test has to cover.

<a id="f4-index"></a>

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

<a id="f4-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f5"></a>

## File 6 — `crates/app/src/ui/window/editor_scroll.rs`

<a id="f5-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 281 |
| Bytes | 13152 (12.8 KiB) |
| Top-level items | 17 |
| Items (nested included) | 17 |
| Functions & methods | 12 |
| Free functions | 12 — 12 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 8 / 12 (66.7%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `editor_scrollbar_frame_units` — 44 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f5-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 12 | 263 | 93.6% |
| use | 1 | 1 | 0.4% |
| module attr | 4 | 4 | 1.4% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 12 — `&self` 0, `&mut self` 0, `self` 0, no receiver 12, `async` 0
- **Visibility**: 0 `pub`, 12 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 8 / 12 (66.7%) of documentable items

<a id="f5-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use editor_scroll::*;… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–32          25  fn            pub(super)   caret_visibility_scroll_delta                                    
    34–63          30  fn            pub(super)   editor_drag_autoscroll_step                                      
    65–108         44  fn            pub(super)   editor_scrollbar_frame_units                                     
   110–128         19  fn            pub(super)   wrap_aware_visible_units                                         
   130–140         11  fn            pub(super)   scrollbar_progress_from_units                                    
   142–175         34  fn            pub(super)   measured_block_line_height                                       
   177–184          8  fn            pub(super)   stable_block_span                                                
   186–207         22  fn            pub(super)   stable_block_height                                              
   209–223         15  fn            pub(super)   stable_fraction_within_block                                     
   225–254         30  fn            pub(super)   stable_offset_within_block                                       
   256–263          8  fn            pub(super)   center_fixed_row_list_item                                       
   265–281         17  fn            pub(super)   vertical_scrollbar_geometry                                      
```

<a id="f5-impls"></a>

### Impls

_No impl blocks._

<a id="f5-traits"></a>

### Traits

_No trait definitions._

<a id="f5-fns"></a>

### Free functions

12 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–32 | 25 | pub(super) | 3 | 3 | `caret_visibility_scroll_delta` | — |
| 34–63 | 30 | pub(super) | 3 | 3 | `editor_drag_autoscroll_step` | Signed pixels per drag-selection autoscroll tick for a pointer at `pointer_y`, or `None` while the |
| 65–108 | 44 | pub(super) | 4 | 3 | `editor_scrollbar_frame_units` | Resolve one frame of editor scrollbar / minimap geometry. |
| 110–128 | 19 | pub(super) | 0 | 0 | `wrap_aware_visible_units` | How many **source lines** a viewport of `viewport_visual_rows` rows shows in a document that is |
| 130–140 | 11 | pub(super) | 1 | 1 | `scrollbar_progress_from_units` | — |
| 142–175 | 34 | pub(super) | 3 | 2 | `measured_block_line_height` | The mean painted height of the captured lines belonging to `block_index`, in pixels. |
| 177–184 | 8 | pub(super) | 0 | 0 | `stable_block_span` | How many source lines one visual block spans, never zero. |
| 186–207 | 22 | pub(super) | 0 | 0 | `stable_block_height` | The pixel height of one block in the editor's **stable** unit space, from the height of one of |
| 209–223 | 15 | pub(super) | 0 | 0 | `stable_fraction_within_block` | How far into a block a pixel offset reaches, as a fraction of the block's stable height. |
| 225–254 | 30 | pub(super) | 0 | 0 | `stable_offset_within_block` | The pixel offset inside a block that names `target_units`, in the same stable space. |
| 256–263 | 8 | pub(super) | 0 | 0 | `center_fixed_row_list_item` | — |
| 265–281 | 17 | pub(super) | 2 | 1 | `vertical_scrollbar_geometry` | — |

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

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f5-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 65–108 | 44 | pub(super) | — | 4 | 3 | `editor_scrollbar_frame_units` | — |
| 142–175 | 34 | pub(super) | — | 3 | 2 | `measured_block_line_height` | — |
| 34–63 | 30 | pub(super) | — | 3 | 3 | `editor_drag_autoscroll_step` | — |
| 225–254 | 30 | pub(super) | — | 0 | 0 | `stable_offset_within_block` | — |
| 8–32 | 25 | pub(super) | — | 3 | 3 | `caret_visibility_scroll_delta` | — |
| 186–207 | 22 | pub(super) | — | 0 | 0 | `stable_block_height` | — |
| 110–128 | 19 | pub(super) | — | 0 | 0 | `wrap_aware_visible_units` | — |
| 265–281 | 17 | pub(super) | — | 2 | 1 | `vertical_scrollbar_geometry` | — |
| 209–223 | 15 | pub(super) | — | 0 | 0 | `stable_fraction_within_block` | — |
| 130–140 | 11 | pub(super) | — | 1 | 1 | `scrollbar_progress_from_units` | — |
| 177–184 | 8 | pub(super) | — | 0 | 0 | `stable_block_span` | — |
| 256–263 | 8 | pub(super) | — | 0 | 0 | `center_fixed_row_list_item` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 65–108 | 44 | 3 | 4 | `editor_scrollbar_frame_units` | — |
| 34–63 | 30 | 3 | 3 | `editor_drag_autoscroll_step` | — |
| 8–32 | 25 | 3 | 3 | `caret_visibility_scroll_delta` | — |
| 142–175 | 34 | 2 | 3 | `measured_block_line_height` | — |
| 265–281 | 17 | 1 | 2 | `vertical_scrollbar_geometry` | — |
| 130–140 | 11 | 1 | 1 | `scrollbar_progress_from_units` | — |
| 225–254 | 30 | 0 | 0 | `stable_offset_within_block` | — |
| 186–207 | 22 | 0 | 0 | `stable_block_height` | — |
| 110–128 | 19 | 0 | 0 | `wrap_aware_visible_units` | — |
| 209–223 | 15 | 0 | 0 | `stable_fraction_within_block` | — |
| 177–184 | 8 | 0 | 0 | `stable_block_span` | — |
| 256–263 | 8 | 0 | 0 | `center_fixed_row_list_item` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 65–108 | 44 | 4 | 5 | 3 | `editor_scrollbar_frame_units` | — |
| 142–175 | 34 | 3 | 4 | 2 | `measured_block_line_height` | — |
| 34–63 | 30 | 3 | 4 | 3 | `editor_drag_autoscroll_step` | — |
| 8–32 | 25 | 3 | 4 | 3 | `caret_visibility_scroll_delta` | — |
| 265–281 | 17 | 2 | 3 | 1 | `vertical_scrollbar_geometry` | — |
| 130–140 | 11 | 1 | 2 | 1 | `scrollbar_progress_from_units` | — |
| 225–254 | 30 | 0 | 1 | 0 | `stable_offset_within_block` | — |
| 186–207 | 22 | 0 | 1 | 0 | `stable_block_height` | — |
| 110–128 | 19 | 0 | 1 | 0 | `wrap_aware_visible_units` | — |
| 209–223 | 15 | 0 | 1 | 0 | `stable_fraction_within_block` | — |
| 177–184 | 8 | 0 | 1 | 0 | `stable_block_span` | — |
| 256–263 | 8 | 0 | 1 | 0 | `center_fixed_row_list_item` | — |

<a id="f5-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

12 node(s), 2 resolved edge(s). 26 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 9 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `caret_visibility_scroll_delta` | fn | 8–32 | pub(super) | — |
| `editor_drag_autoscroll_step` | fn | 34–63 | pub(super) | — |
| `editor_scrollbar_frame_units` | fn | 65–108 | pub(super) | — |
| `wrap_aware_visible_units` | fn | 110–128 | pub(super) | — |
| `scrollbar_progress_from_units` | fn | 130–140 | pub(super) | — |
| `measured_block_line_height` | fn | 142–175 | pub(super) | — |
| `stable_block_span` | fn | 177–184 | pub(super) | — |
| `center_fixed_row_list_item` | fn | 256–263 | pub(super) | — |
| `vertical_scrollbar_geometry` | fn | 265–281 | pub(super) | — |

</details>

<a id="f5-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f5-docs"></a>

### Documentation coverage

8 / 12 (66.7%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 12 | 8 | 66.7% | 103 |

**Non-private items with no doc comment** — 4 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–32 | pub(super) | fn | `caret_visibility_scroll_delta` | — |
| 130–140 | pub(super) | fn | `scrollbar_progress_from_units` | — |
| 256–263 | pub(super) | fn | `center_fixed_row_list_item` | — |
| 265–281 | pub(super) | fn | `vertical_scrollbar_geometry` | — |

<a id="f5-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–32 | pub(super) | fn | `caret_visibility_scroll_delta` | `pub(super) fn caret_visibility_scroll_delta(caret_top: f32, caret_height: f32, viewport_top: f32, viewport_bottom: f32)…` |
| 34–63 | pub(super) | fn | `editor_drag_autoscroll_step` | `pub(super) fn editor_drag_autoscroll_step(pointer_y: f32, viewport_top: f32, viewport_height: f32) -> Option<f32>` |
| 65–108 | pub(super) | fn | `editor_scrollbar_frame_units` | `pub(super) fn editor_scrollbar_frame_units(total_units: f32, stable_visible_units: f32, stable_top_units: f32, observed…` |
| 110–128 | pub(super) | fn | `wrap_aware_visible_units` | `pub(super) fn wrap_aware_visible_units(total_units: f32, viewport_visual_rows: f32, total_visual_rows: f32) -> f32` |
| 130–140 | pub(super) | fn | `scrollbar_progress_from_units` | `pub(super) fn scrollbar_progress_from_units(top_units: f32, total_units: f32, visible_units: f32) -> f32` |
| 142–175 | pub(super) | fn | `measured_block_line_height` | `pub(super) fn measured_block_line_height(rows: &[EditorPointerRowLayout], block_index: usize) -> Option<f32>` |
| 177–184 | pub(super) | fn | `stable_block_span` | `pub(super) fn stable_block_span(range: &std::ops::Range<usize>) -> usize` |
| 186–207 | pub(super) | fn | `stable_block_height` | `pub(super) fn stable_block_height(line_height: f32, span: usize) -> f32` |
| 209–223 | pub(super) | fn | `stable_fraction_within_block` | `pub(super) fn stable_fraction_within_block(offset_in_item: Pixels, line_height: f32, span: usize) -> f32` |
| 225–254 | pub(super) | fn | `stable_offset_within_block` | `pub(super) fn stable_offset_within_block(target_units: f32, block_start: usize, line_height: f32, span: usize) -> Pixels` |
| 256–263 | pub(super) | fn | `center_fixed_row_list_item` | `pub(super) fn center_fixed_row_list_item(list: &ListState, index: usize, row_height: f32)` |
| 265–281 | pub(super) | fn | `vertical_scrollbar_geometry` | `pub(super) fn vertical_scrollbar_geometry(viewport_height: f32, visible_fraction: f32, progress: f32, min_thumb: f32) -…` |

<a id="f5-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f5-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f5-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 13 | 4.6% |
| Comment | 110 | 39.1% |
| Code | 158 | 56.2% |
| Total | 281 | 100% |

- Inside a top-level item (attributes and doc comments included): **268** (95.4%)
- Outside every top-level item: **13** — 13 blank, 0 comment, 0 code

<a id="f5-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **4 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f5-docs)

<a id="f5-index"></a>

### Index A–Z

Every item, alphabetically. 17 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use editor_scroll…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use editor_scroll`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `caret_visibility_scroll_delta` | fn | 8–32 | 25 | pub(super) | — |
| `center_fixed_row_list_item` | fn | 256–263 | 8 | pub(super) | — |
| `editor_drag_autoscroll_step` | fn | 34–63 | 30 | pub(super) | — |
| `editor_scrollbar_frame_units` | fn | 65–108 | 44 | pub(super) | — |
| `measured_block_line_height` | fn | 142–175 | 34 | pub(super) | — |
| `scrollbar_progress_from_units` | fn | 130–140 | 11 | pub(super) | — |
| `stable_block_height` | fn | 186–207 | 22 | pub(super) | — |
| `stable_block_span` | fn | 177–184 | 8 | pub(super) | — |
| `stable_fraction_within_block` | fn | 209–223 | 15 | pub(super) | — |
| `stable_offset_within_block` | fn | 225–254 | 30 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `vertical_scrollbar_geometry` | fn | 265–281 | 17 | pub(super) | — |
| `wrap_aware_visible_units` | fn | 110–128 | 19 | pub(super) | — |

</details>

<a id="f5-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/editor_scroll.rs` -o `crates/app/src/ui/window/editor_scroll.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f6"></a>

## File 7 — `crates/app/src/ui/window/editor_shaping.rs`

<a id="f6-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 229 |
| Bytes | 8360 (8.2 KiB) |
| Top-level items | 13 |
| Items (nested included) | 13 |
| Functions & methods | 8 |
| Free functions | 8 — 8 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 8 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `editor_shaped_text_runs` — 61 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f6-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 8 | 215 | 93.9% |
| use | 1 | 1 | 0.4% |
| module attr | 4 | 4 | 1.7% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 8 — `&self` 0, `&mut self` 0, `self` 0, no receiver 8, `async` 0
- **Visibility**: 0 `pub`, 8 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 8 (0.0%) of documentable items

<a id="f6-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use editor_shaping::*… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–18          11  fn            pub(super)   editor_block_layout_for_line                                     
    20–48          29  fn            pub(super)   editor_block_has_dynamic_decorations                             
    50–64          15  fn            pub(super)   editor_block_is_shaped_line_eligible                             
    66–126         61  fn            pub(super)   editor_shaped_text_runs                                          
   128–145         18  fn            pub(super)   shape_editor_static_line                                         
   147–171         25  fn            pub(super)   shape_editor_number                                              
   173–198         26  fn            pub(super)   code_block_rounding                                              
   200–229         30  fn            pub(super)   code_block_copy_range                                            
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
| 8–18 | 11 | pub(super) | 0 | 1 | `editor_block_layout_for_line` | — |
| 20–48 | 29 | pub(super) | 0 | 3 | `editor_block_has_dynamic_decorations` | — |
| 50–64 | 15 | pub(super) | 0 | 1 | `editor_block_is_shaped_line_eligible` | — |
| 66–126 | 61 | pub(super) | 6 | 3 | `editor_shaped_text_runs` | — |
| 128–145 | 18 | pub(super) | 0 | 0 | `shape_editor_static_line` | — |
| 147–171 | 25 | pub(super) | 0 | 0 | `shape_editor_number` | — |
| 173–198 | 26 | pub(super) | 6 | 2 | `code_block_rounding` | — |
| 200–229 | 30 | pub(super) | 4 | 2 | `code_block_copy_range` | — |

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

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f6-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 66–126 | 61 | pub(super) | — | 6 | 3 | `editor_shaped_text_runs` | — |
| 200–229 | 30 | pub(super) | — | 4 | 2 | `code_block_copy_range` | — |
| 20–48 | 29 | pub(super) | — | 0 | 3 | `editor_block_has_dynamic_decorations` | — |
| 173–198 | 26 | pub(super) | — | 6 | 2 | `code_block_rounding` | — |
| 147–171 | 25 | pub(super) | — | 0 | 0 | `shape_editor_number` | — |
| 128–145 | 18 | pub(super) | — | 0 | 0 | `shape_editor_static_line` | — |
| 50–64 | 15 | pub(super) | — | 0 | 1 | `editor_block_is_shaped_line_eligible` | — |
| 8–18 | 11 | pub(super) | — | 0 | 1 | `editor_block_layout_for_line` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 66–126 | 61 | 3 | 6 | `editor_shaped_text_runs` | — |
| 20–48 | 29 | 3 | 0 | `editor_block_has_dynamic_decorations` | — |
| 200–229 | 30 | 2 | 4 | `code_block_copy_range` | — |
| 173–198 | 26 | 2 | 6 | `code_block_rounding` | — |
| 50–64 | 15 | 1 | 0 | `editor_block_is_shaped_line_eligible` | — |
| 8–18 | 11 | 1 | 0 | `editor_block_layout_for_line` | — |
| 147–171 | 25 | 0 | 0 | `shape_editor_number` | — |
| 128–145 | 18 | 0 | 0 | `shape_editor_static_line` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 66–126 | 61 | 6 | 7 | 3 | `editor_shaped_text_runs` | — |
| 173–198 | 26 | 6 | 7 | 2 | `code_block_rounding` | — |
| 200–229 | 30 | 4 | 5 | 2 | `code_block_copy_range` | — |
| 20–48 | 29 | 0 | 1 | 3 | `editor_block_has_dynamic_decorations` | — |
| 147–171 | 25 | 0 | 1 | 0 | `shape_editor_number` | — |
| 128–145 | 18 | 0 | 1 | 0 | `shape_editor_static_line` | — |
| 50–64 | 15 | 0 | 1 | 1 | `editor_block_is_shaped_line_eligible` | — |
| 8–18 | 11 | 0 | 1 | 1 | `editor_block_layout_for_line` | — |

<a id="f6-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

8 node(s), 1 resolved edge(s). 47 distinct call(s) on a receiver other than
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
| `editor_block_layout_for_line` | fn | 8–18 | pub(super) | — |
| `editor_block_has_dynamic_decorations` | fn | 20–48 | pub(super) | — |
| `editor_block_is_shaped_line_eligible` | fn | 50–64 | pub(super) | — |
| `shape_editor_number` | fn | 147–171 | pub(super) | — |
| `code_block_rounding` | fn | 173–198 | pub(super) | — |
| `code_block_copy_range` | fn | 200–229 | pub(super) | — |

</details>

<a id="f6-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f6-docs"></a>

### Documentation coverage

0 / 8 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 8 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 8 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–18 | pub(super) | fn | `editor_block_layout_for_line` | — |
| 20–48 | pub(super) | fn | `editor_block_has_dynamic_decorations` | — |
| 50–64 | pub(super) | fn | `editor_block_is_shaped_line_eligible` | — |
| 66–126 | pub(super) | fn | `editor_shaped_text_runs` | — |
| 128–145 | pub(super) | fn | `shape_editor_static_line` | — |
| 147–171 | pub(super) | fn | `shape_editor_number` | — |
| 173–198 | pub(super) | fn | `code_block_rounding` | — |
| 200–229 | pub(super) | fn | `code_block_copy_range` | — |

<a id="f6-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–18 | pub(super) | fn | `editor_block_layout_for_line` | `pub(super) fn editor_block_layout_for_line(layouts: &[EditorBlockLayout], line_index: usize) -> Option<&EditorBlockLayo…` |
| 20–48 | pub(super) | fn | `editor_block_has_dynamic_decorations` | `pub(super) fn editor_block_has_dynamic_decorations(block: &VisualBlock, caret: Option<SourceOffset>, selection: Option<…` |
| 50–64 | pub(super) | fn | `editor_block_is_shaped_line_eligible` | `pub(super) fn editor_block_is_shaped_line_eligible(prepared: &editor_block::PreparedBlock) -> bool` |
| 66–126 | pub(super) | fn | `editor_shaped_text_runs` | `pub(super) fn editor_shaped_text_runs(prepared: &editor_block::PreparedBlock, font_family: &str) -> Vec<TextRun>` |
| 128–145 | pub(super) | fn | `shape_editor_static_line` | `pub(super) fn shape_editor_static_line(prepared: &editor_block::PreparedBlock, font_family: &str, editor_font_size: f32…` |
| 147–171 | pub(super) | fn | `shape_editor_number` | `pub(super) fn shape_editor_number(value: usize, font_family: &str, editor_font_size: f32, ui_zoom: f32, window: &mut Wi…` |
| 173–198 | pub(super) | fn | `code_block_rounding` | `pub(super) fn code_block_rounding(map: &DisplayMap, index: usize) -> (bool, bool)` |
| 200–229 | pub(super) | fn | `code_block_copy_range` | `pub(super) fn code_block_copy_range(map: &DisplayMap, source: &str, index: usize) -> Option<Range<usize>>` |

<a id="f6-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f6-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f6-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 13 | 5.7% |
| Comment | 20 | 8.7% |
| Code | 196 | 85.6% |
| Total | 229 | 100% |

- Inside a top-level item (attributes and doc comments included): **220** (96.1%)
- Outside every top-level item: **9** — 9 blank, 0 comment, 0 code

<a id="f6-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **8 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f6-docs)

<a id="f6-index"></a>

### Index A–Z

Every item, alphabetically. 13 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use editor_shapin…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use editor_shaping`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `code_block_copy_range` | fn | 200–229 | 30 | pub(super) | — |
| `code_block_rounding` | fn | 173–198 | 26 | pub(super) | — |
| `editor_block_has_dynamic_decorations` | fn | 20–48 | 29 | pub(super) | — |
| `editor_block_is_shaped_line_eligible` | fn | 50–64 | 15 | pub(super) | — |
| `editor_block_layout_for_line` | fn | 8–18 | 11 | pub(super) | — |
| `editor_shaped_text_runs` | fn | 66–126 | 61 | pub(super) | — |
| `shape_editor_number` | fn | 147–171 | 25 | pub(super) | — |
| `shape_editor_static_line` | fn | 128–145 | 18 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f6-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/editor_shaping.rs` -o `crates/app/src/ui/window/editor_shaping.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f7"></a>

## File 8 — `crates/app/src/ui/window/external_flat.rs`

<a id="f7-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 218 |
| Bytes | 9536 (9.3 KiB) |
| Top-level items | 14 |
| Items (nested included) | 14 |
| Functions & methods | 9 |
| Free functions | 9 — 9 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 7 / 9 (77.8%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `external_status_control` — 68 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f7-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 9 | 203 | 93.1% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 1.8% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 9 — `&self` 0, `&mut self` 0, `self` 0, no receiver 9, `async` 0
- **Visibility**: 0 `pub`, 9 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 7 / 9 (77.8%) of documentable items

<a id="f7-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use external_flat::*;… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–17          10  fn            pub(super)   effective_external_status                                        
    19–32          14  fn            pub(super)   external_entry_needs_save_as                                     
    34–56          23  fn            pub(super)   external_status_color                                            
    58–64           7  fn            pub(super)   external_status_has_dot                                          
    66–133         68  fn            pub(super)   external_status_control                                          
   135–158         24  fn            pub(super)   flat_node_display_name                                           
   160–184         25  fn            pub(super)   flat_row_preview                                                 
   186–201         16  fn            pub(super)   flat_preview_window                                              
   203–218         16  fn            pub(super)   tree_projection_cache_matches                                    
```

<a id="f7-impls"></a>

### Impls

_No impl blocks._

<a id="f7-traits"></a>

### Traits

_No trait definitions._

<a id="f7-fns"></a>

### Free functions

9 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–17 | 10 | pub(super) | 1 | 2 | `effective_external_status` | — |
| 19–32 | 14 | pub(super) | 2 | 1 | `external_entry_needs_save_as` | Whether "Save" has to ask for a path before it can write the mirror out. |
| 34–56 | 23 | pub(super) | 4 | 1 | `external_status_color` | The colour that marks a mirror's status. |
| 58–64 | 7 | pub(super) | 0 | 0 | `external_status_has_dot` | Whether a mirror's status earns a dot, or only the remove control. |
| 66–133 | 68 | pub(super) | 1 | 4 | `external_status_control` | The mirror status control: a status dot that becomes the remove cross under the pointer. |
| 135–158 | 24 | pub(super) | 2 | 2 | `flat_node_display_name` | The name a flat file row shows and is matched on. |
| 160–184 | 25 | pub(super) | 2 | 2 | `flat_row_preview` | The single-line text preview a two-line flat row shows for a note body. |
| 186–201 | 16 | pub(super) | 0 | 0 | `flat_preview_window` | The row indices whose previews the two-line flat list keeps warm. |
| 203–218 | 16 | pub(super) | 0 | 0 | `tree_projection_cache_matches` | — |

<a id="f7-types"></a>

### Types

_No type definitions._

<a id="f7-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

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
| 66–133 | 68 | pub(super) | — | 1 | 4 | `external_status_control` | — |
| 160–184 | 25 | pub(super) | — | 2 | 2 | `flat_row_preview` | — |
| 135–158 | 24 | pub(super) | — | 2 | 2 | `flat_node_display_name` | — |
| 34–56 | 23 | pub(super) | — | 4 | 1 | `external_status_color` | — |
| 186–201 | 16 | pub(super) | — | 0 | 0 | `flat_preview_window` | — |
| 203–218 | 16 | pub(super) | — | 0 | 0 | `tree_projection_cache_matches` | — |
| 19–32 | 14 | pub(super) | — | 2 | 1 | `external_entry_needs_save_as` | — |
| 8–17 | 10 | pub(super) | — | 1 | 2 | `effective_external_status` | — |
| 58–64 | 7 | pub(super) | — | 0 | 0 | `external_status_has_dot` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 66–133 | 68 | 4 | 1 | `external_status_control` | — |
| 160–184 | 25 | 2 | 2 | `flat_row_preview` | — |
| 135–158 | 24 | 2 | 2 | `flat_node_display_name` | — |
| 8–17 | 10 | 2 | 1 | `effective_external_status` | — |
| 34–56 | 23 | 1 | 4 | `external_status_color` | — |
| 19–32 | 14 | 1 | 2 | `external_entry_needs_save_as` | — |
| 186–201 | 16 | 0 | 0 | `flat_preview_window` | — |
| 203–218 | 16 | 0 | 0 | `tree_projection_cache_matches` | — |
| 58–64 | 7 | 0 | 0 | `external_status_has_dot` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 34–56 | 23 | 4 | 5 | 1 | `external_status_color` | — |
| 160–184 | 25 | 2 | 3 | 2 | `flat_row_preview` | — |
| 135–158 | 24 | 2 | 3 | 2 | `flat_node_display_name` | — |
| 19–32 | 14 | 2 | 3 | 1 | `external_entry_needs_save_as` | — |
| 66–133 | 68 | 1 | 2 | 4 | `external_status_control` | — |
| 8–17 | 10 | 1 | 2 | 2 | `effective_external_status` | — |
| 186–201 | 16 | 0 | 1 | 0 | `flat_preview_window` | — |
| 203–218 | 16 | 0 | 1 | 0 | `tree_projection_cache_matches` | — |
| 58–64 | 7 | 0 | 1 | 0 | `external_status_has_dot` | — |

<a id="f7-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

9 node(s), 2 resolved edge(s). 46 distinct call(s) on a receiver other than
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
| `effective_external_status` | fn | 8–17 | pub(super) | — |
| `external_entry_needs_save_as` | fn | 19–32 | pub(super) | — |
| `flat_node_display_name` | fn | 135–158 | pub(super) | — |
| `flat_row_preview` | fn | 160–184 | pub(super) | — |
| `flat_preview_window` | fn | 186–201 | pub(super) | — |
| `tree_projection_cache_matches` | fn | 203–218 | pub(super) | — |

</details>

<a id="f7-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f7-docs"></a>

### Documentation coverage

7 / 9 (77.8%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 9 | 7 | 77.8% | 58 |

**Non-private items with no doc comment** — 2 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–17 | pub(super) | fn | `effective_external_status` | — |
| 203–218 | pub(super) | fn | `tree_projection_cache_matches` | — |

<a id="f7-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–17 | pub(super) | fn | `effective_external_status` | `pub(super) fn effective_external_status(persisted: ExternalFileStatus, has_live_unsaved_edits: bool) -> ExternalFileSta…` |
| 19–32 | pub(super) | fn | `external_entry_needs_save_as` | `pub(super) fn external_entry_needs_save_as(entry: &ExternalEntry) -> bool` |
| 34–56 | pub(super) | fn | `external_status_color` | `pub(super) fn external_status_color(status: ExternalFileStatus) -> theme::ThemeColorToken` |
| 58–64 | pub(super) | fn | `external_status_has_dot` | `pub(super) fn external_status_has_dot(status: ExternalFileStatus) -> bool` |
| 66–133 | pub(super) | fn | `external_status_control` | `pub(super) fn external_status_control(id: &str, status: ExternalFileStatus, relative_path: VaultRelativePath, weak: Wea…` |
| 135–158 | pub(super) | fn | `flat_node_display_name` | `pub(super) fn flat_node_display_name(external_entries: &HashMap<VaultRelativePath,(ExternalFileStatus, String)>, node:…` |
| 160–184 | pub(super) | fn | `flat_row_preview` | `pub(super) fn flat_row_preview(body: &str) -> String` |
| 186–201 | pub(super) | fn | `flat_preview_window` | `pub(super) fn flat_preview_window(top_index: usize, row_count: usize) -> Range<usize>` |
| 203–218 | pub(super) | fn | `tree_projection_cache_matches` | `pub(super) fn tree_projection_cache_matches(cache: &TreeProjectionCache, tree: &VaultTreeSnapshot, sort_mode: TreeSortM…` |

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
| Blank | 10 | 4.6% |
| Comment | 67 | 30.7% |
| Code | 141 | 64.7% |
| Total | 218 | 100% |

- Inside a top-level item (attributes and doc comments included): **208** (95.4%)
- Outside every top-level item: **10** — 10 blank, 0 comment, 0 code

<a id="f7-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **2 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f7-docs)

<a id="f7-index"></a>

### Index A–Z

Every item, alphabetically. 14 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use external_flat…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use external_flat`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `effective_external_status` | fn | 8–17 | 10 | pub(super) | — |
| `external_entry_needs_save_as` | fn | 19–32 | 14 | pub(super) | — |
| `external_status_color` | fn | 34–56 | 23 | pub(super) | — |
| `external_status_control` | fn | 66–133 | 68 | pub(super) | — |
| `external_status_has_dot` | fn | 58–64 | 7 | pub(super) | — |
| `flat_node_display_name` | fn | 135–158 | 24 | pub(super) | — |
| `flat_preview_window` | fn | 186–201 | 16 | pub(super) | — |
| `flat_row_preview` | fn | 160–184 | 25 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `tree_projection_cache_matches` | fn | 203–218 | 16 | pub(super) | — |

</details>

<a id="f7-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/external_flat.rs` -o `crates/app/src/ui/window/external_flat.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f8"></a>

## File 9 — `crates/app/src/ui/window/find_helpers.rs`

<a id="f8-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `find_match_outline_overlay` — 81 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f8-summary"></a>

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

<a id="f8-lines"></a>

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

<a id="f8-impls"></a>

### Impls

_No impl blocks._

<a id="f8-traits"></a>

### Traits

_No trait definitions._

<a id="f8-fns"></a>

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

<a id="f8-types"></a>

### Types

_No type definitions._

<a id="f8-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f8-mods"></a>

### Modules

_No modules._

<a id="f8-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f8-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f8-metrics"></a>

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

<a id="f8-graph"></a>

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

<a id="f8-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f8-docs"></a>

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

<a id="f8-pub"></a>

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

<a id="f8-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f8-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f8-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 6 | 3.0% |
| Comment | 83 | 41.9% |
| Code | 109 | 55.1% |
| Total | 198 | 100% |

- Inside a top-level item (attributes and doc comments included): **192** (97.0%)
- Outside every top-level item: **6** — 6 blank, 0 comment, 0 code

<a id="f8-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **1 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f8-docs)

<a id="f8-index"></a>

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

<a id="f8-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f9"></a>

## File 10 — `crates/app/src/ui/window/fmt.rs`

<a id="f9-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `breadcrumb_parts` — 27 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f9-summary"></a>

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

<a id="f9-lines"></a>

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

<a id="f9-impls"></a>

### Impls

_No impl blocks._

<a id="f9-traits"></a>

### Traits

_No trait definitions._

<a id="f9-fns"></a>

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

<a id="f9-types"></a>

### Types

_No type definitions._

<a id="f9-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f9-mods"></a>

### Modules

_No modules._

<a id="f9-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 80–80 | — | const | `MAX_RUN` | `const MAX_RUN: usize` | — |

<a id="f9-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f9-metrics"></a>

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

<a id="f9-graph"></a>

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

<a id="f9-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f9-docs"></a>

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

<a id="f9-pub"></a>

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

<a id="f9-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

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

<a id="f9-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **7 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f9-docs)

3. **1 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

<a id="f9-index"></a>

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

<a id="f9-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f10"></a>

## File 11 — `crates/app/src/ui/window/git.rs`

<a id="f10-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 1967 |
| Bytes | 82266 (80.3 KiB) |
| Top-level items | 6 |
| Items (nested included) | 36 |
| Functions & methods | 30 |
| Free functions | 0 — 0 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 31 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 1960 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 8–1967 | 1960 | 99.6% | 30 items |

<a id="f10-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| method | 30 | 1929 | 98.1% |
| impl | 1 | 1960 | 99.6% |
| use | 1 | 1 | 0.1% |
| module attr | 4 | 4 | 0.2% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 30 — `&self` 5, `&mut self` 25, `self` 0, no receiver 0, `async` 0
- **Visibility**: 0 `pub`, 16 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 20 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 31 (0.0%) of documentable items

<a id="f10-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! A feature slice of `impl WorkspaceWindow`, moved out of `wi… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! The methods are moved verbatim. Inherent methods resolve by… 
     4–4            1  module attr   —            //! `mod.rs` is still callable from here; only what the parent…  
     6–6            1  use           —            super::*                                                         
     8–1967      1960  impl          —            impl WorkspaceWindow                                             → [impl](#f10-at-8)
```

<a id="f10-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl WorkspaceWindow`](#f10-at-8) | impl | 8–1967 | 1960 | 99.6% | 30 | 30 |

<a id="f10-at-8"></a>

#### `impl WorkspaceWindow` — lines 8–1967 · 1960 lines · 30 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 9–48 | 40 | pub(super) | &mut self | 3 | 1 | `dispatch_git_rename_operation` | — |
| 50–78 | 29 | pub(super) | &mut self | 4 | 3 | `step_git_history_preview` | — |
| 80–99 | 20 | pub(super) | &mut self | 1 | 1 | `close_git_preview` | — |
| 101–119 | 19 | pub(super) | &mut self | 0 | 0 | `reset_git_view_for_navigation` | — |
| 121–126 | 6 | pub(super) | &mut self | 1 | 1 | `schedule_git_status_refresh` | — |
| 128–168 | 41 | pub(super) | &mut self | 5 | 2 | `maybe_dispatch_git_changes` | — |
| 170–196 | 27 | pub(super) | &mut self | 3 | 2 | `maybe_auto_commit_git` | — |
| 198–222 | 25 | — | &mut self | 3 | 3 | `set_git_change_staged` | — |
| 224–243 | 20 | — | &mut self | 2 | 1 | `commit_git_staged` | — |
| 245–264 | 20 | — | &mut self | 2 | 1 | `commit_git_all` | — |
| 266–292 | 27 | — | &mut self | 2 | 1 | `commit_git_change` | — |
| 294–342 | 49 | pub(super) | &mut self | 5 | 2 | `maybe_dispatch_git_status` | — |
| 344–721 | 378 | pub(super) | &mut self | 51 | 8 | `apply_git_result` | — |
| 723–744 | 22 | — | &mut self | 2 | 1 | `initialize_git_repo` | — |
| 746–761 | 16 | — | &mut self | 1 | 1 | `restore_git_rename_edit` | — |
| 763–788 | 26 | — | &mut self | 1 | 2 | `dispatch_git_commit` | — |
| 790–842 | 53 | — | &mut self | 5 | 2 | `request_git_commit` | — |
| 844–870 | 27 | pub(super) | &mut self | 2 | 2 | `advance_pending_git_commit` | — |
| 872–913 | 42 | — | &mut self | 5 | 3 | `request_git_history` | — |
| 915–924 | 10 | — | &mut self | 1 | 2 | `toggle_git_history` | — |
| 926–975 | 50 | — | &mut self | 2 | 3 | `request_git_preview` | — |
| 977–1034 | 58 | — | &mut self | 3 | 3 | `restore_git_preview` | — |
| 1036–1045 | 10 | — | &mut self | 1 | 1 | `show_git_changes` | — |
| 1047–1296 | 250 | pub(super) | &mut self | 10 | 8 | `render_git_changes_sidebar` | — |
| 1298–1360 | 63 | pub(super) | &self | 6 | 3 | `render_git_sidebar_callout` | — |
| 1362–1380 | 19 | pub(super) | &self | 0 | 1 | `rail_git_changes_button` | — |
| 1382–1447 | 66 | pub(super) | &self | 4 | 3 | `render_git_navigation_controls` | — |
| 1449–1462 | 14 | — | &self | 0 | 4 | `active_git_file_changed` | — |
| 1464–1814 | 351 | pub(super) | &mut self | 16 | 9 | `render_git_history_popup` | — |
| 1816–1966 | 151 | pub(super) | &self | 3 | 3 | `render_git_rename_prompt` | — |

<a id="f10-traits"></a>

### Traits

_No trait definitions._

<a id="f10-fns"></a>

### Free functions

_No free functions._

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
| 344–721 | 378 | pub(super) | &mut self | 51 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 1464–1814 | 351 | pub(super) | &mut self | 16 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 1047–1296 | 250 | pub(super) | &mut self | 10 | 8 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 1816–1966 | 151 | pub(super) | &self | 3 | 3 | `render_git_rename_prompt` | `impl WorkspaceWindow` |
| 1382–1447 | 66 | pub(super) | &self | 4 | 3 | `render_git_navigation_controls` | `impl WorkspaceWindow` |
| 1298–1360 | 63 | pub(super) | &self | 6 | 3 | `render_git_sidebar_callout` | `impl WorkspaceWindow` |
| 977–1034 | 58 | — | &mut self | 3 | 3 | `restore_git_preview` | `impl WorkspaceWindow` |
| 790–842 | 53 | — | &mut self | 5 | 2 | `request_git_commit` | `impl WorkspaceWindow` |
| 926–975 | 50 | — | &mut self | 2 | 3 | `request_git_preview` | `impl WorkspaceWindow` |
| 294–342 | 49 | pub(super) | &mut self | 5 | 2 | `maybe_dispatch_git_status` | `impl WorkspaceWindow` |
| 872–913 | 42 | — | &mut self | 5 | 3 | `request_git_history` | `impl WorkspaceWindow` |
| 128–168 | 41 | pub(super) | &mut self | 5 | 2 | `maybe_dispatch_git_changes` | `impl WorkspaceWindow` |
| 9–48 | 40 | pub(super) | &mut self | 3 | 1 | `dispatch_git_rename_operation` | `impl WorkspaceWindow` |
| 50–78 | 29 | pub(super) | &mut self | 4 | 3 | `step_git_history_preview` | `impl WorkspaceWindow` |
| 170–196 | 27 | pub(super) | &mut self | 3 | 2 | `maybe_auto_commit_git` | `impl WorkspaceWindow` |
| 266–292 | 27 | — | &mut self | 2 | 1 | `commit_git_change` | `impl WorkspaceWindow` |
| 844–870 | 27 | pub(super) | &mut self | 2 | 2 | `advance_pending_git_commit` | `impl WorkspaceWindow` |
| 763–788 | 26 | — | &mut self | 1 | 2 | `dispatch_git_commit` | `impl WorkspaceWindow` |
| 198–222 | 25 | — | &mut self | 3 | 3 | `set_git_change_staged` | `impl WorkspaceWindow` |
| 723–744 | 22 | — | &mut self | 2 | 1 | `initialize_git_repo` | `impl WorkspaceWindow` |
| 80–99 | 20 | pub(super) | &mut self | 1 | 1 | `close_git_preview` | `impl WorkspaceWindow` |
| 224–243 | 20 | — | &mut self | 2 | 1 | `commit_git_staged` | `impl WorkspaceWindow` |
| 245–264 | 20 | — | &mut self | 2 | 1 | `commit_git_all` | `impl WorkspaceWindow` |
| 101–119 | 19 | pub(super) | &mut self | 0 | 0 | `reset_git_view_for_navigation` | `impl WorkspaceWindow` |
| 1362–1380 | 19 | pub(super) | &self | 0 | 1 | `rail_git_changes_button` | `impl WorkspaceWindow` |
| 746–761 | 16 | — | &mut self | 1 | 1 | `restore_git_rename_edit` | `impl WorkspaceWindow` |
| 1449–1462 | 14 | — | &self | 0 | 4 | `active_git_file_changed` | `impl WorkspaceWindow` |
| 915–924 | 10 | — | &mut self | 1 | 2 | `toggle_git_history` | `impl WorkspaceWindow` |
| 1036–1045 | 10 | — | &mut self | 1 | 1 | `show_git_changes` | `impl WorkspaceWindow` |
| 121–126 | 6 | pub(super) | &mut self | 1 | 1 | `schedule_git_status_refresh` | `impl WorkspaceWindow` |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 1464–1814 | 351 | 9 | 16 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 344–721 | 378 | 8 | 51 | `apply_git_result` | `impl WorkspaceWindow` |
| 1047–1296 | 250 | 8 | 10 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 1449–1462 | 14 | 4 | 0 | `active_git_file_changed` | `impl WorkspaceWindow` |
| 1816–1966 | 151 | 3 | 3 | `render_git_rename_prompt` | `impl WorkspaceWindow` |
| 1382–1447 | 66 | 3 | 4 | `render_git_navigation_controls` | `impl WorkspaceWindow` |
| 1298–1360 | 63 | 3 | 6 | `render_git_sidebar_callout` | `impl WorkspaceWindow` |
| 977–1034 | 58 | 3 | 3 | `restore_git_preview` | `impl WorkspaceWindow` |
| 926–975 | 50 | 3 | 2 | `request_git_preview` | `impl WorkspaceWindow` |
| 872–913 | 42 | 3 | 5 | `request_git_history` | `impl WorkspaceWindow` |
| 50–78 | 29 | 3 | 4 | `step_git_history_preview` | `impl WorkspaceWindow` |
| 198–222 | 25 | 3 | 3 | `set_git_change_staged` | `impl WorkspaceWindow` |
| 790–842 | 53 | 2 | 5 | `request_git_commit` | `impl WorkspaceWindow` |
| 294–342 | 49 | 2 | 5 | `maybe_dispatch_git_status` | `impl WorkspaceWindow` |
| 128–168 | 41 | 2 | 5 | `maybe_dispatch_git_changes` | `impl WorkspaceWindow` |
| 170–196 | 27 | 2 | 3 | `maybe_auto_commit_git` | `impl WorkspaceWindow` |
| 844–870 | 27 | 2 | 2 | `advance_pending_git_commit` | `impl WorkspaceWindow` |
| 763–788 | 26 | 2 | 1 | `dispatch_git_commit` | `impl WorkspaceWindow` |
| 915–924 | 10 | 2 | 1 | `toggle_git_history` | `impl WorkspaceWindow` |
| 9–48 | 40 | 1 | 3 | `dispatch_git_rename_operation` | `impl WorkspaceWindow` |
| 266–292 | 27 | 1 | 2 | `commit_git_change` | `impl WorkspaceWindow` |
| 723–744 | 22 | 1 | 2 | `initialize_git_repo` | `impl WorkspaceWindow` |
| 80–99 | 20 | 1 | 1 | `close_git_preview` | `impl WorkspaceWindow` |
| 224–243 | 20 | 1 | 2 | `commit_git_staged` | `impl WorkspaceWindow` |
| 245–264 | 20 | 1 | 2 | `commit_git_all` | `impl WorkspaceWindow` |
| 1362–1380 | 19 | 1 | 0 | `rail_git_changes_button` | `impl WorkspaceWindow` |
| 746–761 | 16 | 1 | 1 | `restore_git_rename_edit` | `impl WorkspaceWindow` |
| 1036–1045 | 10 | 1 | 1 | `show_git_changes` | `impl WorkspaceWindow` |
| 121–126 | 6 | 1 | 1 | `schedule_git_status_refresh` | `impl WorkspaceWindow` |
| 101–119 | 19 | 0 | 0 | `reset_git_view_for_navigation` | `impl WorkspaceWindow` |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 344–721 | 378 | 51 | 52 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 1464–1814 | 351 | 16 | 17 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 1047–1296 | 250 | 10 | 11 | 8 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 1298–1360 | 63 | 6 | 7 | 3 | `render_git_sidebar_callout` | `impl WorkspaceWindow` |
| 790–842 | 53 | 5 | 6 | 2 | `request_git_commit` | `impl WorkspaceWindow` |
| 294–342 | 49 | 5 | 6 | 2 | `maybe_dispatch_git_status` | `impl WorkspaceWindow` |
| 872–913 | 42 | 5 | 6 | 3 | `request_git_history` | `impl WorkspaceWindow` |
| 128–168 | 41 | 5 | 6 | 2 | `maybe_dispatch_git_changes` | `impl WorkspaceWindow` |
| 1382–1447 | 66 | 4 | 5 | 3 | `render_git_navigation_controls` | `impl WorkspaceWindow` |
| 50–78 | 29 | 4 | 5 | 3 | `step_git_history_preview` | `impl WorkspaceWindow` |
| 1816–1966 | 151 | 3 | 4 | 3 | `render_git_rename_prompt` | `impl WorkspaceWindow` |
| 977–1034 | 58 | 3 | 4 | 3 | `restore_git_preview` | `impl WorkspaceWindow` |
| 9–48 | 40 | 3 | 4 | 1 | `dispatch_git_rename_operation` | `impl WorkspaceWindow` |
| 170–196 | 27 | 3 | 4 | 2 | `maybe_auto_commit_git` | `impl WorkspaceWindow` |
| 198–222 | 25 | 3 | 4 | 3 | `set_git_change_staged` | `impl WorkspaceWindow` |
| 926–975 | 50 | 2 | 3 | 3 | `request_git_preview` | `impl WorkspaceWindow` |
| 844–870 | 27 | 2 | 3 | 2 | `advance_pending_git_commit` | `impl WorkspaceWindow` |
| 266–292 | 27 | 2 | 3 | 1 | `commit_git_change` | `impl WorkspaceWindow` |
| 723–744 | 22 | 2 | 3 | 1 | `initialize_git_repo` | `impl WorkspaceWindow` |
| 224–243 | 20 | 2 | 3 | 1 | `commit_git_staged` | `impl WorkspaceWindow` |
| 245–264 | 20 | 2 | 3 | 1 | `commit_git_all` | `impl WorkspaceWindow` |
| 763–788 | 26 | 1 | 2 | 2 | `dispatch_git_commit` | `impl WorkspaceWindow` |
| 80–99 | 20 | 1 | 2 | 1 | `close_git_preview` | `impl WorkspaceWindow` |
| 746–761 | 16 | 1 | 2 | 1 | `restore_git_rename_edit` | `impl WorkspaceWindow` |
| 915–924 | 10 | 1 | 2 | 2 | `toggle_git_history` | `impl WorkspaceWindow` |
| 1036–1045 | 10 | 1 | 2 | 1 | `show_git_changes` | `impl WorkspaceWindow` |
| 121–126 | 6 | 1 | 2 | 1 | `schedule_git_status_refresh` | `impl WorkspaceWindow` |
| 1362–1380 | 19 | 0 | 1 | 1 | `rail_git_changes_button` | `impl WorkspaceWindow` |
| 101–119 | 19 | 0 | 1 | 0 | `reset_git_view_for_navigation` | `impl WorkspaceWindow` |
| 1449–1462 | 14 | 0 | 1 | 4 | `active_git_file_changed` | `impl WorkspaceWindow` |

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 344–721 | 378 | 3 | `apply_git_result` | `impl WorkspaceWindow` |

<a id="f10-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

30 node(s), 13 resolved edge(s). 413 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 14 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `dispatch_git_rename_operation` | method | 9–48 | pub(super) | `impl WorkspaceWindow` |
| `maybe_dispatch_git_changes` | method | 128–168 | pub(super) | `impl WorkspaceWindow` |
| `maybe_auto_commit_git` | method | 170–196 | pub(super) | `impl WorkspaceWindow` |
| `set_git_change_staged` | method | 198–222 | — | `impl WorkspaceWindow` |
| `commit_git_staged` | method | 224–243 | — | `impl WorkspaceWindow` |
| `commit_git_all` | method | 245–264 | — | `impl WorkspaceWindow` |
| `commit_git_change` | method | 266–292 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_git_status` | method | 294–342 | pub(super) | `impl WorkspaceWindow` |
| `initialize_git_repo` | method | 723–744 | — | `impl WorkspaceWindow` |
| `show_git_changes` | method | 1036–1045 | — | `impl WorkspaceWindow` |
| `render_git_changes_sidebar` | method | 1047–1296 | pub(super) | `impl WorkspaceWindow` |
| `render_git_sidebar_callout` | method | 1298–1360 | pub(super) | `impl WorkspaceWindow` |
| `rail_git_changes_button` | method | 1362–1380 | pub(super) | `impl WorkspaceWindow` |
| `render_git_rename_prompt` | method | 1816–1966 | pub(super) | `impl WorkspaceWindow` |

</details>

<a id="f10-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 10 | 50–1034 | 628 | 31.9% | `step_git_history_preview`, `close_git_preview`, `reset_git_view_for_navigation`, `schedule_git_status_refresh` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 10 items**

- `step_git_history_preview` — 50–78
- `close_git_preview` — 80–99
- `reset_git_view_for_navigation` — 101–119
- `schedule_git_status_refresh` — 121–126
- `apply_git_result` — 344–721
- `restore_git_rename_edit` — 746–761
- `request_git_history` — 872–913
- `toggle_git_history` — 915–924
- `request_git_preview` — 926–975
- `restore_git_preview` — 977–1034

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 5 | 881 | 45.7% | 1047–1966 |
| `apply_…` | 1 | 378 | 19.6% | 344–721 |
| `request_…` | 3 | 145 | 7.5% | 790–975 |
| `maybe_…` | 3 | 117 | 6.1% | 128–342 |
| `restore_…` | 2 | 74 | 3.8% | 746–1034 |
| `commit_…` | 3 | 67 | 3.5% | 224–292 |
| `dispatch_…` | 2 | 66 | 3.4% | 9–788 |
| `step_…` | 1 | 29 | 1.5% | 50–78 |
| `advance_…` | 1 | 27 | 1.4% | 844–870 |
| `set_…` | 1 | 25 | 1.3% | 198–222 |
| `initialize_…` | 1 | 22 | 1.1% | 723–744 |
| `close_…` | 1 | 20 | 1.0% | 80–99 |
| `rail_…` | 1 | 19 | 1.0% | 1362–1380 |
| `reset_…` | 1 | 19 | 1.0% | 101–119 |
| `active_…` | 1 | 14 | 0.7% | 1449–1462 |
| `show_…` | 1 | 10 | 0.5% | 1036–1045 |
| `toggle_…` | 1 | 10 | 0.5% | 915–924 |
| `schedule_…` | 1 | 6 | 0.3% | 121–126 |

<a id="f10-docs"></a>

### Documentation coverage

0 / 31 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| method | 30 | 0 | 0.0% | 0 |
| impl | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 16 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 9–48 | pub(super) | method | `dispatch_git_rename_operation` | `impl WorkspaceWindow` |
| 50–78 | pub(super) | method | `step_git_history_preview` | `impl WorkspaceWindow` |
| 80–99 | pub(super) | method | `close_git_preview` | `impl WorkspaceWindow` |
| 101–119 | pub(super) | method | `reset_git_view_for_navigation` | `impl WorkspaceWindow` |
| 121–126 | pub(super) | method | `schedule_git_status_refresh` | `impl WorkspaceWindow` |
| 128–168 | pub(super) | method | `maybe_dispatch_git_changes` | `impl WorkspaceWindow` |
| 170–196 | pub(super) | method | `maybe_auto_commit_git` | `impl WorkspaceWindow` |
| 294–342 | pub(super) | method | `maybe_dispatch_git_status` | `impl WorkspaceWindow` |
| 344–721 | pub(super) | method | `apply_git_result` | `impl WorkspaceWindow` |
| 844–870 | pub(super) | method | `advance_pending_git_commit` | `impl WorkspaceWindow` |
| 1047–1296 | pub(super) | method | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 1298–1360 | pub(super) | method | `render_git_sidebar_callout` | `impl WorkspaceWindow` |
| 1362–1380 | pub(super) | method | `rail_git_changes_button` | `impl WorkspaceWindow` |
| 1382–1447 | pub(super) | method | `render_git_navigation_controls` | `impl WorkspaceWindow` |
| 1464–1814 | pub(super) | method | `render_git_history_popup` | `impl WorkspaceWindow` |
| 1816–1966 | pub(super) | method | `render_git_rename_prompt` | `impl WorkspaceWindow` |

**Undocumented methods of `impl WorkspaceWindow`** — 30 of 30 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 9–48 | 40 | `dispatch_git_rename_operation` |
| 50–78 | 29 | `step_git_history_preview` |
| 80–99 | 20 | `close_git_preview` |
| 101–119 | 19 | `reset_git_view_for_navigation` |
| 121–126 | 6 | `schedule_git_status_refresh` |
| 128–168 | 41 | `maybe_dispatch_git_changes` |
| 170–196 | 27 | `maybe_auto_commit_git` |
| 198–222 | 25 | `set_git_change_staged` |
| 224–243 | 20 | `commit_git_staged` |
| 245–264 | 20 | `commit_git_all` |
| 266–292 | 27 | `commit_git_change` |
| 294–342 | 49 | `maybe_dispatch_git_status` |
| 344–721 | 378 | `apply_git_result` |
| 723–744 | 22 | `initialize_git_repo` |
| 746–761 | 16 | `restore_git_rename_edit` |
| 763–788 | 26 | `dispatch_git_commit` |
| 790–842 | 53 | `request_git_commit` |
| 844–870 | 27 | `advance_pending_git_commit` |
| 872–913 | 42 | `request_git_history` |
| 915–924 | 10 | `toggle_git_history` |
| 926–975 | 50 | `request_git_preview` |
| 977–1034 | 58 | `restore_git_preview` |
| 1036–1045 | 10 | `show_git_changes` |
| 1047–1296 | 250 | `render_git_changes_sidebar` |
| 1298–1360 | 63 | `render_git_sidebar_callout` |
| 1362–1380 | 19 | `rail_git_changes_button` |
| 1382–1447 | 66 | `render_git_navigation_controls` |
| 1449–1462 | 14 | `active_git_file_changed` |
| 1464–1814 | 351 | `render_git_history_popup` |
| 1816–1966 | 151 | `render_git_rename_prompt` |

</details>

<a id="f10-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 9–48 | pub(super) | method | `dispatch_git_rename_operation` | `pub(super) fn dispatch_git_rename_operation(&mut self, from: VaultRelativePath, to: VaultRelativePath)` |
| 50–78 | pub(super) | method | `step_git_history_preview` | `pub(super) fn step_git_history_preview(&mut self, down: bool, cx: &mut Context<Self>) -> bool` |
| 80–99 | pub(super) | method | `close_git_preview` | `pub(super) fn close_git_preview(&mut self) -> bool` |
| 101–119 | pub(super) | method | `reset_git_view_for_navigation` | `pub(super) fn reset_git_view_for_navigation(&mut self)` |
| 121–126 | pub(super) | method | `schedule_git_status_refresh` | `pub(super) fn schedule_git_status_refresh(&mut self)` |
| 128–168 | pub(super) | method | `maybe_dispatch_git_changes` | `pub(super) fn maybe_dispatch_git_changes(&mut self) -> bool` |
| 170–196 | pub(super) | method | `maybe_auto_commit_git` | `pub(super) fn maybe_auto_commit_git(&mut self) -> bool` |
| 294–342 | pub(super) | method | `maybe_dispatch_git_status` | `pub(super) fn maybe_dispatch_git_status(&mut self) -> bool` |
| 344–721 | pub(super) | method | `apply_git_result` | `pub(super) fn apply_git_result(&mut self, result: GitResult, cx: &mut Context<Self>)` |
| 844–870 | pub(super) | method | `advance_pending_git_commit` | `pub(super) fn advance_pending_git_commit(&mut self, document_id: DocumentId, cx: &mut Context<Self>)` |
| 1047–1296 | pub(super) | method | `render_git_changes_sidebar` | `pub(super) fn render_git_changes_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div` |
| 1298–1360 | pub(super) | method | `render_git_sidebar_callout` | `pub(super) fn render_git_sidebar_callout(&self, cx: &mut Context<Self>) -> Option<gpui::Div>` |
| 1362–1380 | pub(super) | method | `rail_git_changes_button` | `pub(super) fn rail_git_changes_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |
| 1382–1447 | pub(super) | method | `render_git_navigation_controls` | `pub(super) fn render_git_navigation_controls(&self, cx: &mut Context<Self>) -> gpui::Div` |
| 1464–1814 | pub(super) | method | `render_git_history_popup` | `pub(super) fn render_git_history_popup(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |
| 1816–1966 | pub(super) | method | `render_git_rename_prompt` | `pub(super) fn render_git_rename_prompt(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |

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
| Blank | 46 | 2.3% |
| Comment | 35 | 1.8% |
| Code | 1886 | 95.9% |
| Total | 1967 | 100% |

- Inside a top-level item (attributes and doc comments included): **1965** (99.9%)
- Outside every top-level item: **2** — 2 blank, 0 comment, 0 code

<a id="f10-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 30 methods over 1960 lines (99.6% of the file) at 8–1967. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **`impl WorkspaceWindow::apply_git_result` is 378 lines** (344–721) with 51 branches. Long and branchy: the body is doing several jobs at once.

3. **`impl WorkspaceWindow::render_git_history_popup` is 351 lines** (1464–1814) with 16 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_git_changes_sidebar` is 250 lines** (1047–1296) with 10 branches. Long and branchy: the body is doing several jobs at once.

5. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

6. **16 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f10-docs)

7. **`impl WorkspaceWindow::render_git_history_popup` nests 9 deep** (1464–1814). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

8. **`impl WorkspaceWindow::apply_git_result` nests 8 deep** (344–721). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

9. **`impl WorkspaceWindow::render_git_changes_sidebar` nests 8 deep** (1047–1296). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

10. **`impl WorkspaceWindow::apply_git_result` has 51 branches** (344–721). The number of paths through it is what a test has to cover.

11. **Fewer than half of the documentable items are documented** (0 / 31). In a file this size the doc comment is the only thing that survives a move.

12. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

13. **3 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

<a id="f10-index"></a>

### Index A–Z

Every item, alphabetically. 36 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! A feature slice of `impl WorkspaceWindow`, moved out of…`` | module attr | 1–1 | 1 | — | — |
| `//! The methods are moved verbatim. Inherent methods resolv…` | module attr | 3–3 | 1 | — | — |
| ``//! `mod.rs` is still callable from here; only what the par…`` | module attr | 4–4 | 1 | — | — |
| `active_git_file_changed` | method | 1449–1462 | 14 | — | `impl WorkspaceWindow` |
| `advance_pending_git_commit` | method | 844–870 | 27 | pub(super) | `impl WorkspaceWindow` |
| `apply_git_result` | method | 344–721 | 378 | pub(super) | `impl WorkspaceWindow` |
| `close_git_preview` | method | 80–99 | 20 | pub(super) | `impl WorkspaceWindow` |
| `commit_git_all` | method | 245–264 | 20 | — | `impl WorkspaceWindow` |
| `commit_git_change` | method | 266–292 | 27 | — | `impl WorkspaceWindow` |
| `commit_git_staged` | method | 224–243 | 20 | — | `impl WorkspaceWindow` |
| `dispatch_git_commit` | method | 763–788 | 26 | — | `impl WorkspaceWindow` |
| `dispatch_git_rename_operation` | method | 9–48 | 40 | pub(super) | `impl WorkspaceWindow` |
| `impl WorkspaceWindow` | impl | 8–1967 | 1960 | — | — |
| `initialize_git_repo` | method | 723–744 | 22 | — | `impl WorkspaceWindow` |
| `maybe_auto_commit_git` | method | 170–196 | 27 | pub(super) | `impl WorkspaceWindow` |
| `maybe_dispatch_git_changes` | method | 128–168 | 41 | pub(super) | `impl WorkspaceWindow` |
| `maybe_dispatch_git_status` | method | 294–342 | 49 | pub(super) | `impl WorkspaceWindow` |
| `rail_git_changes_button` | method | 1362–1380 | 19 | pub(super) | `impl WorkspaceWindow` |
| `render_git_changes_sidebar` | method | 1047–1296 | 250 | pub(super) | `impl WorkspaceWindow` |
| `render_git_history_popup` | method | 1464–1814 | 351 | pub(super) | `impl WorkspaceWindow` |
| `render_git_navigation_controls` | method | 1382–1447 | 66 | pub(super) | `impl WorkspaceWindow` |
| `render_git_rename_prompt` | method | 1816–1966 | 151 | pub(super) | `impl WorkspaceWindow` |
| `render_git_sidebar_callout` | method | 1298–1360 | 63 | pub(super) | `impl WorkspaceWindow` |
| `request_git_commit` | method | 790–842 | 53 | — | `impl WorkspaceWindow` |
| `request_git_history` | method | 872–913 | 42 | — | `impl WorkspaceWindow` |
| `request_git_preview` | method | 926–975 | 50 | — | `impl WorkspaceWindow` |
| `reset_git_view_for_navigation` | method | 101–119 | 19 | pub(super) | `impl WorkspaceWindow` |
| `restore_git_preview` | method | 977–1034 | 58 | — | `impl WorkspaceWindow` |
| `restore_git_rename_edit` | method | 746–761 | 16 | — | `impl WorkspaceWindow` |
| `schedule_git_status_refresh` | method | 121–126 | 6 | pub(super) | `impl WorkspaceWindow` |
| `set_git_change_staged` | method | 198–222 | 25 | — | `impl WorkspaceWindow` |
| `show_git_changes` | method | 1036–1045 | 10 | — | `impl WorkspaceWindow` |
| `step_git_history_preview` | method | 50–78 | 29 | pub(super) | `impl WorkspaceWindow` |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `toggle_git_history` | method | 915–924 | 10 | — | `impl WorkspaceWindow` |

</details>

<a id="f10-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/git.rs` -o `crates/app/src/ui/window/git.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f11"></a>

## File 12 — `crates/app/src/ui/window/iteration27_rename_tests.rs`

<a id="f11-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` — 46 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f11-summary"></a>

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

<a id="f11-lines"></a>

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

<a id="f11-impls"></a>

### Impls

_No impl blocks._

<a id="f11-traits"></a>

### Traits

_No trait definitions._

<a id="f11-fns"></a>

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

<a id="f11-types"></a>

### Types

_No type definitions._

<a id="f11-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f11-mods"></a>

### Modules

_No modules._

<a id="f11-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f11-tests"></a>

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

<a id="f11-metrics"></a>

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

<a id="f11-graph"></a>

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

<a id="f11-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f11-docs"></a>

### Documentation coverage

16 / 21 (76.2%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 21 | 16 | 76.2% | 49 |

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

<a id="f11-audit"></a>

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

<a id="f11-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 23 | 5.1% |
| Comment | 98 | 21.7% |
| Code | 330 | 73.2% |
| Total | 451 | 100% |

- Inside a top-level item (attributes and doc comments included): **430** (95.3%)
- Outside every top-level item: **21** — 21 blank, 0 comment, 0 code

<a id="f11-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **The tests are more than half the file** (428 of 451 lines, 21 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

2. **21 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

3. **1 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

4. **83 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f11-index"></a>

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

<a id="f11-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f12"></a>

## File 13 — `crates/app/src/ui/window/iteration33_table_layout_tests.rs`

<a id="f12-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `table_column_metrics_are_cached_per_table_and_typography` — 34 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f12-summary"></a>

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

<a id="f12-lines"></a>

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

<a id="f12-impls"></a>

### Impls

_No impl blocks._

<a id="f12-traits"></a>

### Traits

_No trait definitions._

<a id="f12-fns"></a>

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

<a id="f12-types"></a>

### Types

_No type definitions._

<a id="f12-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f12-mods"></a>

### Modules

_No modules._

<a id="f12-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f12-tests"></a>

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

<a id="f12-metrics"></a>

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

<a id="f12-graph"></a>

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

<a id="f12-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f12-docs"></a>

### Documentation coverage

1 / 8 (12.5%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 8 | 1 | 12.5% | 2 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f12-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f12-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 1–1 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L1 — `super::*`

</details>

<a id="f12-audit"></a>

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

<a id="f12-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 8 | 4.9% |
| Comment | 28 | 17.1% |
| Code | 128 | 78.0% |
| Total | 164 | 100% |

- Inside a top-level item (attributes and doc comments included): **156** (95.1%)
- Outside every top-level item: **8** — 8 blank, 0 comment, 0 code

<a id="f12-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **The tests are more than half the file** (142 of 164 lines, 6 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

2. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

3. **3 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

4. **27 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f12-index"></a>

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

<a id="f12-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f13"></a>

## File 14 — `crates/app/src/ui/window/landing.rs`

<a id="f13-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `impl LandingWindow` — 437 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl LandingWindow` | impl | 24–460 | 437 | 64.5% | 13 items |
| `impl Render for LandingWindow` | trait impl | 462–678 | 217 | 32.0% | 1 items |
| `LandingWindow` | struct | 14–22 | 9 | 1.3% | 7 members |
| `VaultManagerMenuState` | struct | 8–12 | 5 | 0.7% | 2 members |

<a id="f13-summary"></a>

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

<a id="f13-lines"></a>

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
    24–460        437  impl          —            impl LandingWindow                                               → [impl](#f13-at-24)
   462–678        217  trait impl    —            impl Render for LandingWindow                                    → [impl](#f13-at-462)
```

<a id="f13-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl LandingWindow`](#f13-at-24) | impl | 24–460 | 437 | 64.5% | 13 | 13 |
| [`impl Render for LandingWindow`](#f13-at-462) | trait impl | 462–678 | 217 | 32.0% | 1 | 1 |

<a id="f13-at-24"></a>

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

<a id="f13-at-462"></a>

#### `impl Render for LandingWindow` — lines 462–678 · 217 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 463–677 | 215 | — | &mut self | 0 | 2 | `render` | — |

<a id="f13-traits"></a>

### Traits

_No trait definitions._

<a id="f13-fns"></a>

### Free functions

_No free functions._

<a id="f13-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 8–12 | 5 | — | struct | `VaultManagerMenuState` | 2 | Clone, Debug | — |
| 14–22 | 9 | pub | struct | `LandingWindow` | 7 | — | — |

<a id="f13-members"></a>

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

<a id="f13-mods"></a>

### Modules

_No modules._

<a id="f13-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f13-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f13-metrics"></a>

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

<a id="f13-graph"></a>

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

<a id="f13-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f13-docs"></a>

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

<a id="f13-pub"></a>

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

<a id="f13-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f13-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f13-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 20 | 2.9% |
| Comment | 4 | 0.6% |
| Code | 654 | 96.5% |
| Total | 678 | 100% |

- Inside a top-level item (attributes and doc comments included): **673** (99.3%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f13-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`impl Render for LandingWindow::render` is 215 lines** (463–677) with 0 branches. Long and branchy: the body is doing several jobs at once.

2. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

3. **4 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f13-docs)

4. **`impl LandingWindow::open_path` nests 7 deep** (83–142). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

5. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f13-index"></a>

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

<a id="f13-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f14"></a>

## File 15 — `crates/app/src/ui/window/lifecycle_helpers.rs`

<a id="f14-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 237 |
| Bytes | 9428 (9.2 KiB) |
| Top-level items | 9 |
| Items (nested included) | 9 |
| Functions & methods | 4 |
| Free functions | 4 — 4 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 1 / 4 (25.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `start_initial_index` — 121 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f14-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 4 | 227 | 95.8% |
| use | 1 | 1 | 0.4% |
| module attr | 4 | 4 | 1.7% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 4 — `&self` 0, `&mut self` 0, `self` 0, no receiver 4, `async` 0
- **Visibility**: 0 `pub`, 4 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 1 / 4 (25.0%) of documentable items

<a id="f14-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use lifecycle_helpers… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–70          63  fn            pub(super)   start_watcher_service                                            
    72–192        121  fn            pub(super)   start_initial_index                                              
   194–217         24  fn            pub(super)   index_document                                                   
   219–237         19  fn            pub(super)   focus_mode_panel_transition                                      
```

<a id="f14-impls"></a>

### Impls

_No impl blocks._

<a id="f14-traits"></a>

### Traits

_No trait definitions._

<a id="f14-fns"></a>

### Free functions

4 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–70 | 63 | pub(super) | 9 | 5 | `start_watcher_service` | — |
| 72–192 | 121 | pub(super) | 13 | 6 | `start_initial_index` | — |
| 194–217 | 24 | pub(super) | 0 | 1 | `index_document` | — |
| 219–237 | 19 | pub(super) | 2 | 3 | `focus_mode_panel_transition` | Pure form of the editor-fullscreen panel memory, so the transition table is testable without a |

<a id="f14-types"></a>

### Types

_No type definitions._

<a id="f14-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f14-mods"></a>

### Modules

_No modules._

<a id="f14-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f14-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f14-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 72–192 | 121 | pub(super) | — | 13 | 6 | `start_initial_index` | — |
| 8–70 | 63 | pub(super) | — | 9 | 5 | `start_watcher_service` | — |
| 194–217 | 24 | pub(super) | — | 0 | 1 | `index_document` | — |
| 219–237 | 19 | pub(super) | — | 2 | 3 | `focus_mode_panel_transition` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 72–192 | 121 | 6 | 13 | `start_initial_index` | — |
| 8–70 | 63 | 5 | 9 | `start_watcher_service` | — |
| 219–237 | 19 | 3 | 2 | `focus_mode_panel_transition` | — |
| 194–217 | 24 | 1 | 0 | `index_document` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 72–192 | 121 | 13 | 14 | 6 | `start_initial_index` | — |
| 8–70 | 63 | 9 | 10 | 5 | `start_watcher_service` | — |
| 219–237 | 19 | 2 | 3 | 3 | `focus_mode_panel_transition` | — |
| 194–217 | 24 | 0 | 1 | 1 | `index_document` | — |

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 72–192 | 121 | 1 | `start_initial_index` | — |
| 8–70 | 63 | 1 | `start_watcher_service` | — |

<a id="f14-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

4 node(s), 0 resolved edge(s). 55 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 4 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `start_watcher_service` | fn | 8–70 | pub(super) | — |
| `start_initial_index` | fn | 72–192 | pub(super) | — |
| `index_document` | fn | 194–217 | pub(super) | — |
| `focus_mode_panel_transition` | fn | 219–237 | pub(super) | — |

</details>

<a id="f14-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f14-docs"></a>

### Documentation coverage

1 / 4 (25.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 4 | 1 | 25.0% | 6 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–70 | pub(super) | fn | `start_watcher_service` | — |
| 72–192 | pub(super) | fn | `start_initial_index` | — |
| 194–217 | pub(super) | fn | `index_document` | — |

<a id="f14-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–70 | pub(super) | fn | `start_watcher_service` | `pub(super) fn start_watcher_service(root: inkvault_core::VaultRoot, tree: inkvault_core::vault::VaultTreeSnapshot, reco…` |
| 72–192 | pub(super) | fn | `start_initial_index` | `pub(super) fn start_initial_index(root: inkvault_core::VaultRoot, tree: inkvault_core::vault::VaultTreeSnapshot, extern…` |
| 194–217 | pub(super) | fn | `index_document` | `pub(super) fn index_document(document: &Document, fingerprint: ContentFingerprint, file_name_override: Option<&str>) ->…` |
| 219–237 | pub(super) | fn | `focus_mode_panel_transition` | `pub(super) fn focus_mode_panel_transition(panel_open: bool, remembered: bool, focus_active: bool) -> (bool, bool)` |

<a id="f14-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f14-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f14-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 5 | 2.1% |
| Comment | 13 | 5.5% |
| Code | 219 | 92.4% |
| Total | 237 | 100% |

- Inside a top-level item (attributes and doc comments included): **232** (97.9%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f14-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f14-docs)

3. **`start_initial_index` nests 6 deep** (72–192). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

4. **2 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

<a id="f14-index"></a>

### Index A–Z

Every item, alphabetically. 9 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use lifecycle_hel…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use lifecycle_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `focus_mode_panel_transition` | fn | 219–237 | 19 | pub(super) | — |
| `index_document` | fn | 194–217 | 24 | pub(super) | — |
| `start_initial_index` | fn | 72–192 | 121 | pub(super) | — |
| `start_watcher_service` | fn | 8–70 | 63 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f14-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/lifecycle_helpers.rs` -o `crates/app/src/ui/window/lifecycle_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f15"></a>

## File 16 — `crates/app/src/ui/window/mod.rs`

<a id="f15-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 26599 |
| Bytes | 1209751 (1181.4 KiB) |
| Top-level items | 279 |
| Items (nested included) | 881 |
| Functions & methods | 603 |
| Free functions | 1 — 1 top-level, 0 declared inside a body |
| Impl blocks | 12 |
| Trait impls | 7 |
| Types | 72 |
| Traits | 0 |
| Tests | 0 in 3 test module(s) |
| Doc coverage | 274 / 853 (32.1%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 3 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 22472 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 2479–24950 | 22472 | 84.5% | 553 items |
| `impl Render for EditorSurface` | trait impl | 25512–26277 | 766 | 2.9% | 1 items |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 24983–25498 | 516 | 1.9% | 8 items |
| `WorkspaceWindow` | struct | 2068–2460 | 393 | 1.5% | 187 members |
| `impl Render for WorkspaceWindow` | trait impl | 26279–26518 | 240 | 0.9% | 1 items |
| `impl EditorTextLayout` | impl | 1055–1292 | 238 | 0.9% | 9 items |
| `impl EditorSurface` | impl | 1765–1857 | 93 | 0.3% | 4 items |
| `impl EditorPreparedBlockCache` | impl | 1532–1602 | 71 | 0.3% | 4 items |
| `impl EditorShapedLineCache` | impl | 1604–1671 | 68 | 0.3% | 4 items |
| `impl EditorNumberShapeCache` | impl | 1673–1740 | 68 | 0.3% | 4 items |
| `impl SettingsSection` | impl | 831–870 | 40 | 0.2% | 3 items |
| `EditorScrollRequest` | struct | 1973–2007 | 35 | 0.1% | 5 members |

<a id="f15-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 1 | 15 | 0.1% |
| method | 602 | 24103 | 90.6% |
| struct | 55 | 863 | 3.2% |
| enum | 17 | 158 | 0.6% |
| type alias | 2 | 14 | 0.1% |
| impl | 12 | 23128 | 87.0% |
| trait impl | 7 | 1595 | 6.0% |
| const | 130 | 440 | 1.7% |
| mod | 27 | 30 | 0.1% |
| use | 28 | 172 | 0.6% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 603 — `&self` 171, `&mut self` 421, `self` 3, no receiver 8, `async` 0
- **Visibility**: 4 `pub`, 1 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 876 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 274 / 853 (32.1%) of documentable items

<a id="f15-lines"></a>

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
   365–365          1  mod           —            chrome_helpers                                                   
   366–366          1  use           —            chrome_helpers::*                                                
   368–373          6  const         —            TOP_CHROME_COLLAPSED_WIDTH                                       
   375–381          7  const         —            SEARCH_MIN_INDEXED_QUERY_CHARS                                   
   382–382          1  const         —            GIT_HISTORY_POPUP_GAP                                            
   383–383          1  const         —            EDITOR_SCROLL_FALLBACK_ROW_HEIGHT                                
   388–388          1  const         —            EDITOR_DRAG_AUTOSCROLL_BAND                                      
   389–389          1  const         —            EDITOR_DRAG_AUTOSCROLL_MAX_STEP                                  
   390–390          1  const         —            EDITOR_DRAG_AUTOSCROLL_TICK                                      
   394–394          1  const         —            EDITOR_LIST_OVERDRAW_PX                                          
   398–398          1  const         —            EDITOR_PREPARED_BLOCK_CACHE_LIMIT                                
   399–399          1  const         —            EDITOR_SHAPED_LINE_CACHE_LIMIT                                   
   400–400          1  const         —            EDITOR_NUMBER_SHAPE_CACHE_LIMIT                                  
   401–403          3  const         —            EDITOR_TABLE_METRICS_CACHE_LIMIT                                 
   404–405          2  const         —            TABLE_CELL_PADDING_X                                             
   406–407          2  const         —            TABLE_CELL_RULE_WIDTH                                            
   408–409          2  const         —            TABLE_ROW_EDGE_WIDTH                                             
   410–410          1  const         —            TRANSFORM_PREVIEW_OVERDRAW_PX                                    
   411–411          1  const         —            GIT_STATUS_DELAY                                                 
   412–412          1  const         —            GIT_CHANGES_REFRESH_INTERVAL                                     
   413–413          1  const         —            GIT_HISTORY_LIMIT                                                
   414–414          1  const         —            MINIMAP_UPDATE_DELAY                                             
   415–415          1  const         —            MINIMAP_RETRY_DELAY                                              
   416–416          1  const         —            MINIMAP_AUTO_LINE_THRESHOLD                                      
   417–417          1  const         —            MINIMAP_WHEEL_LINE_PX                                            
   418–418          1  const         —            MINIMAP_WHEEL_SCROLL_MULTIPLIER                                  
   419–419          1  const         —            MINIMAP_DRAG_THRESHOLD_PX                                        
   420–420          1  const         —            SCROLL_TO_TOP_FRAMES                                             
   421–421          1  const         —            SCROLL_TO_TOP_FRAME                                              
   422–431         10  const         —            EDITOR_SCROLL_TWEEN_FRAMES                                       
   432–432          1  const         —            EDITOR_SCROLL_TWEEN_FRAME                                        
   433–447         15  const         —            PAGE_SCROLL_OVERLAP_LINES                                        
   448–450          3  const         —            PAGE_SCROLL_HISTORY_LIMIT                                        
   451–451          1  const         —            BASE_REM_SIZE                                                    
   452–452          1  const         —            UI_ZOOM_STEP                                                     
   453–454          2  const         —            EDITOR_FONT_SIZE_STEP                                            
   455–457          3  const         —            EDITOR_FONT_SIZE_MIN                                             
   458–458          1  const         —            EDITOR_FONT_SIZE_MAX                                             
   459–461          3  const         —            FIND_FIELD_FONT_BASE                                             
   463–469          7  const         —            FIND_BAR_STANDARD_WIDTH                                          
   470–474          5  const         —            FIND_BAR_MIN_WIDTH                                               
   475–476          2  const         —            FIND_BAR_EDGE_INSET                                              
   477–484          8  const         —            FIND_BAR_WIDEN_STRIP_WIDTH                                       
   485–489          5  const         —            FIND_BAR_CONTROL_SIZE                                            
   490–491          2  const         —            FIND_BAR_OPTION_SIZE                                             
   492–498          7  const         —            FIND_BAR_OPTIONS_WIDTH                                           
   499–500          2  const         —            FIND_BAR_GAP                                                     
   501–503          3  const         —            FIND_BAR_OPTION_GAP                                              
   504–508          5  const         —            FIND_BAR_ACTION_WIDTH                                            
   509–510          2  const         —            FIND_BAR_FIELD_COLUMN                                            
   511–533         23  const         —            FIND_BAR_COLUMNS                                                 
   535–540          6  const         —            FIND_BAR_ALL_WIDTH                                               
   542–547          6  const         —            _                                                                
   549–550          2  const         —            FIND_EVENT_TTL                                                   
   552–557          6  const         —            FIND_EVENT_FADE                                                  
   559–564          6  const         —            FIND_COUNT_ALPHA                                                 
   565–565          1  const         —            FIND_COUNT_EMPTY_ALPHA                                           
   566–566          1  const         —            FIND_EVENT_ALPHA                                                 
   568–575          8  const         —            FIND_REGEX_METACHARACTERS                                        
   577–582          6  const         —            FIND_END_OF_MATCHES_NOTICE                                       
   583–583          1  const         —            FIND_START_OF_MATCHES_NOTICE                                     
   584–590          7  const         —            FIND_COUNT_PENDING_LABEL                                         
   591–593          3  const         —            FIND_NO_MORE_BELOW                                               
   594–594          1  const         —            FIND_NO_MORE_ABOVE                                               
   596–600          5  const         —            FIND_MATCH_OUTLINE_WIDTH                                         
   601–606          6  const         —            FIND_MATCH_CORNER_RADIUS                                         
   608–613          6  const         —            TOOLTIP_PREVIEW_LINE_CHARS                                       
   615–615          1  mod           —            search_helpers                                                   
   616–616          1  use           —            search_helpers::*                                                
   618–618          1  mod           —            editor_page_math                                                 
   619–619          1  use           —            editor_page_math::*                                              
   621–627          7  const         —            SPINNER_GLYPH_STEP                                               
   629–637          9  const         —            TREE_LABEL_OPTIONS                                               
   639–646          8  const         —            TAB_LABEL_TINT_ALPHA                                             
   647–647          1  const         —            TAB_LABEL_TINT_ALPHA_ACTIVE                                      
   649–649          1  mod           —            fmt                                                              
   650–650          1  use           —            fmt::*                                                           
   652–652          1  mod           —            external_flat                                                    
   653–653          1  use           —            external_flat::*                                                 
   655–667         13  struct        —            FlatPreviewEntry                                                 
   669–669          1  mod           —            text_measure                                                     
   670–670          1  use           —            text_measure::*                                                  
   672–672          1  mod           —            landing                                                          
   673–673          1  use           pub          landing::LandingWindow                                           
   675–680          6  enum          —            RenameSurface                                                    
   682–693         12  struct        —            RenameEdit                                                       
   695–700          6  struct        —            ExpectedSelfRename                                               
   702–721         20  struct        —            PendingRenamePreview                                             
   723–734         12  struct        —            PendingGitRenameDecision                                         
   736–742          7  struct        —            GitRenameInFlight                                                
   744–753         10  enum          —            ContextMenuTarget                                                
   755–761          7  struct        —            ContextMenuState                                                 
   763–778         16  struct        —            ContextMenuSpelling                                              
   780–784          5  const         —            CONTEXT_MENU_SPELLING_ROWS                                       
   786–794          9  const         —            CONTEXT_MENU_SPELLING_ROW_IDS                                    
   796–800          5  struct        —            PendingSpellSuggestion                                           
   802–811         10  struct        —            SpellSuggestionMenu                                              
   813–817          5  enum          —            NavigationDisposition                                            
   819–829         11  enum          —            SettingsSection                                                  
   831–870         40  impl          —            impl SettingsSection                                             → [impl](#f15-at-831)
   872–878          7  enum          —            FontSettingTarget                                                
   880–889         10  impl          —            impl FontSettingTarget                                           → [impl](#f15-at-880)
   891–891          1  mod           —            settings                                                         
   892–892          1  use           pub          settings::SettingsWindow                                         
   894–908         15  fn            —            plugin_manifest_color                                            
   910–918          9  enum          —            ScrollbarKind                                                    
   920–924          5  struct        —            ScrollbarDrag                                                    
   926–933          8  struct        —            MinimapPointerGesture                                            
   935–939          5  enum          —            SidebarFileView                                                  
   941–946          6  enum          —            SidebarPanelMode                                                 
   948–954          7  struct        —            TreeDragState                                                    
   956–960          5  enum          —            ActivityRailSection                                              
   962–966          5  struct        —            ActivityRailItem                                                 
   968–973          6  struct        —            ActivityRailDragState                                            
   975–982          8  type alias    —            SidebarFilterState                                               
   984–1002        19  enum          —            FileOperationKind                                                
  1004–1022        19  impl          —            impl FileOperationKind                                           → [impl](#f15-at-1004)
  1024–1028         5  struct        —            PendingFileOperation                                             
  1030–1034         5  struct        —            PendingVaultSwitch                                               
  1036–1040         5  struct        —            ExternalClosePrompt                                              
  1042–1047         6  struct        —            EditorShapedLineLayout                                           
  1049–1053         5  enum          —            EditorTextLayout                                                 
  1055–1292       238  impl          —            impl EditorTextLayout                                            → [impl](#f15-at-1055)
  1294–1305        12  struct        —            EditorBlockLayout                                                
  1307–1311         5  impl          —            impl EditorBlockLayout                                           → [impl](#f15-at-1307)
  1313–1313         1  mod           —            editor_shaping                                                   
  1314–1314         1  use           —            editor_shaping::*                                                
  1316–1331        16  struct        —            EditorPointerRowLayout                                           
  1333–1340         8  struct        —            EditorPointerCellLayout                                          
  1342–1353        12  struct        —            EditorDragAutoscroll                                             
  1355–1367        13  struct        —            PendingEditorBlockLayout                                         
  1369–1379        11  impl          —            impl PendingEditorBlockLayout                                    → [impl](#f15-at-1369)
  1381–1387         7  struct        —            PendingTransformPreview                                          
  1389–1393         5  struct        —            PluginCommandChoice                                              
  1395–1405        11  struct        —            PluginCommandPicker                                              
  1407–1413         7  struct        —            EditorFontMetricsCache                                           
  1415–1422         8  struct        —            EditorPreparedBlockKey                                           
  1424–1427         4  struct        —            EditorPreparedBlockCacheEntry                                    
  1429–1434         6  struct        —            EditorPreparedBlockCache                                         
  1436–1440         5  struct        —            EditorShapedLineKey                                              
  1442–1445         4  struct        —            EditorShapedLineCacheEntry                                       
  1447–1452         6  struct        —            EditorShapedLineCache                                            
  1454–1459         6  struct        —            EditorNumberShapeKey                                             
  1461–1464         4  struct        —            EditorNumberShapeCacheEntry                                      
  1466–1471         6  struct        —            EditorNumberShapeCache                                           
  1473–1478         6  struct        —            EditorTableMetrics                                               
  1480–1484         5  struct        —            EditorTableMetricsEntry                                          
  1486–1496        11  struct        —            EditorTableMetricsCache                                          
  1498–1530        33  impl          —            impl EditorTableMetricsCache                                     → [impl](#f15-at-1498)
  1532–1602        71  impl          —            impl EditorPreparedBlockCache                                    → [impl](#f15-at-1532)
  1604–1671        68  impl          —            impl EditorShapedLineCache                                       → [impl](#f15-at-1604)
  1673–1740        68  impl          —            impl EditorNumberShapeCache                                      → [impl](#f15-at-1673)
  1742–1749         8  struct        —            EditorTypographySignature                                        
  1751–1763        13  struct        —            EditorSurface                                                    
  1765–1857        93  impl          —            impl EditorSurface                                               → [impl](#f15-at-1765)
  1859–1866         8  struct        —            TreeProjectionCache                                              
  1868–1870         3  struct        —            ControlTooltip                                                   
  1872–1886        15  trait impl    —            impl Render for ControlTooltip                                   → [impl](#f15-at-1872)
  1888–1892         5  enum          —            FileTooltipPlacement                                             
  1894–1902         9  struct        —            FileTooltipOverlay                                               
  1904–1913        10  struct        —            FileTooltipPreview                                               
  1915–1917         3  struct        —            TtsRenderQueueTooltip                                            
  1919–1941        23  trait impl    —            impl Render for TtsRenderQueueTooltip                            → [impl](#f15-at-1919)
  1943–1948         6  struct        —            QueuedTtsRender                                                  
  1950–1954         5  struct        —            PendingTtsConsent                                                
  1956–1963         8  enum          —            PendingTtsAction                                                 
  1965–1971         7  struct        —            PendingReadAloudDocumentChange                                   
  1973–2007        35  struct        —            EditorScrollRequest                                              
  2009–2026        18  enum          —            EditorPageTurn                                                   
  2028–2039        12  struct        —            CodeCopyConfirmation                                             
  2041–2042         2  const         —            CODE_COPY_CONFIRMATION_TTL                                       
  2044–2049         6  const         —            CODE_COPY_CONTROL_MIN_WIDTH                                      
  2051–2066        16  struct        —            ReplaceUndoReveal                                                
  2068–2460       393  struct        pub          WorkspaceWindow                                                  
  2462–2471        10  enum          —            LinkDestination                                                  
  2473–2473         1  mod           —            plugins                                                          
  2475–2475         1  mod           —            git                                                              
  2477–2477         1  mod           —            read_aloud                                                       
  2479–24950    22472  impl          —            impl WorkspaceWindow                                             → [impl](#f15-at-2479)
 24952–24981       30  trait impl    —            impl Drop for WorkspaceWindow                                    → [impl](#f15-at-24952)
 24983–25498      516  trait impl    —            impl EntityInputHandler for WorkspaceWindow                      → [impl](#f15-at-24983)
 25500–25504        5  trait impl    —            impl Focusable for WorkspaceWindow                               → [impl](#f15-at-25500)
 25506–25506        1  mod           —            table_layout                                                     
 25507–25507        1  use           —            table_layout::*                                                  
 25509–25509        1  mod           —            editor_render                                                    
 25510–25510        1  use           —            editor_render::*                                                 
 25512–26277      766  trait impl    —            impl Render for EditorSurface                                    → [impl](#f15-at-25512)
 26279–26518      240  trait impl    —            impl Render for WorkspaceWindow                                  → [impl](#f15-at-26279)
 26520–26520        1  mod           —            find_helpers                                                     
 26521–26521        1  use           —            find_helpers::*                                                  
 26523–26523        1  mod           —            editor_pointer                                                   
 26524–26524        1  use           —            editor_pointer::*                                                
 26526–26526        1  mod           pub(crate)   text_utf16                                                       
 26527–26527        1  use           —            text_utf16::*                                                    
 26529–26529        1  mod           —            rename_helpers                                                   
 26530–26530        1  use           —            rename_helpers::*                                                
 26532–26537        6  enum          —            RenameWordClass                                                  
 26539–26539        1  mod           —            editor_scroll                                                    
 26540–26540        1  use           —            editor_scroll::*                                                 
 26542–26542        1  mod           —            ui_scale                                                         
 26543–26543        1  use           —            ui_scale::*                                                      
 26545–26545        1  mod           —            read_aloud_helpers                                               
 26546–26546        1  use           —            read_aloud_helpers::*                                            
 26548–26560       13  struct        —            EditorScrollbarFrameUnits                                        
 26562–26584       23  enum          —            EditorPositionAuthority                                          
 26586–26586        1  mod           —            lifecycle_helpers                                                
 26587–26587        1  use           —            lifecycle_helpers::*                                             
 26589–26589        1  mod           —            vault_paths                                                      
 26590–26590        1  use           —            vault_paths::*                                                   
 26592–26593        2  mod           —            tests                                                            → [tests](#f15-tests)
 26595–26596        2  mod           —            iteration33_table_layout_tests                                   → [tests](#f15-tests)
 26598–26599        2  mod           —            iteration27_rename_tests                                         → [tests](#f15-tests)
```

<a id="f15-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsSection`](#f15-at-831) | impl | 831–870 | 40 | 0.2% | 3 | 3 |
| [`impl FontSettingTarget`](#f15-at-880) | impl | 880–889 | 10 | 0.0% | 1 | 1 |
| [`impl FileOperationKind`](#f15-at-1004) | impl | 1004–1022 | 19 | 0.1% | 2 | 2 |
| [`impl EditorTextLayout`](#f15-at-1055) | impl | 1055–1292 | 238 | 0.9% | 9 | 9 |
| [`impl EditorBlockLayout`](#f15-at-1307) | impl | 1307–1311 | 5 | 0.0% | 1 | 1 |
| [`impl PendingEditorBlockLayout`](#f15-at-1369) | impl | 1369–1379 | 11 | 0.0% | 1 | 1 |
| [`impl EditorTableMetricsCache`](#f15-at-1498) | impl | 1498–1530 | 33 | 0.1% | 2 | 2 |
| [`impl EditorPreparedBlockCache`](#f15-at-1532) | impl | 1532–1602 | 71 | 0.3% | 4 | 4 |
| [`impl EditorShapedLineCache`](#f15-at-1604) | impl | 1604–1671 | 68 | 0.3% | 4 | 4 |
| [`impl EditorNumberShapeCache`](#f15-at-1673) | impl | 1673–1740 | 68 | 0.3% | 4 | 4 |
| [`impl EditorSurface`](#f15-at-1765) | impl | 1765–1857 | 93 | 0.3% | 4 | 4 |
| [`impl Render for ControlTooltip`](#f15-at-1872) | trait impl | 1872–1886 | 15 | 0.1% | 1 | 1 |
| [`impl Render for TtsRenderQueueTooltip`](#f15-at-1919) | trait impl | 1919–1941 | 23 | 0.1% | 1 | 1 |
| [`impl WorkspaceWindow`](#f15-at-2479) | impl | 2479–24950 | 22472 | 84.5% | 553 | 553 |
| [`impl Drop for WorkspaceWindow`](#f15-at-24952) | trait impl | 24952–24981 | 30 | 0.1% | 1 | 1 |
| [`impl EntityInputHandler for WorkspaceWindow`](#f15-at-24983) | trait impl | 24983–25498 | 516 | 1.9% | 8 | 8 |
| [`impl Focusable for WorkspaceWindow`](#f15-at-25500) | trait impl | 25500–25504 | 5 | 0.0% | 1 | 1 |
| [`impl Render for EditorSurface`](#f15-at-25512) | trait impl | 25512–26277 | 766 | 2.9% | 1 | 1 |
| [`impl Render for WorkspaceWindow`](#f15-at-26279) | trait impl | 26279–26518 | 240 | 0.9% | 1 | 1 |

<a id="f15-at-831"></a>

#### `impl SettingsSection` — lines 831–870 · 40 lines · 3 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 832–843 | 12 | — | self | 8 | 1 | `title` | — |
| 845–856 | 12 | — | self | 8 | 1 | `preference` | — |
| 858–869 | 12 | — | — | 8 | 1 | `from_preference` | — |

<a id="f15-at-880"></a>

#### `impl FontSettingTarget` — lines 880–889 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 881–888 | 8 | — | self | 4 | 1 | `title` | — |

<a id="f15-at-1004"></a>

#### `impl FileOperationKind` — lines 1004–1022 · 19 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1005–1012 | 8 | — | &self | 1 | 1 | `source` | — |
| 1014–1021 | 8 | — | &self | 4 | 1 | `progress_message` | — |

<a id="f15-at-1055"></a>

#### `impl EditorTextLayout` — lines 1055–1292 · 238 lines · 9 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1056–1061 | 6 | — | &self | 2 | 1 | `len` | — |
| 1063–1068 | 6 | — | &self | 2 | 1 | `line_height` | — |
| 1070–1077 | 8 | — | &self | 2 | 3 | `bounds` | — |
| 1079–1091 | 13 | — | &self | 2 | 2 | `position_for_index` | — |
| 1093–1114 | 22 | — | &self | 0 | 5 | `starts_a_wrapped_row` | Whether `index` sits exactly on a soft-wrap boundary — that is, whether it is the first byte |
| 1116–1131 | 16 | — | &self | 1 | 1 | `caret_position_for_index` | Caret affinity differs from selection geometry at an exact soft-wrap boundary: GPUI's |
| 1133–1185 | 53 | — | &self | 1 | 3 | `spoken_row_extent` | The **visual row** that `index` starts on, as `(top, width)` in window coordinates: where |
| 1187–1269 | 83 | — | &self | 3 | 4 | `range_row_rects` | The rectangles a byte range covers, one per visual row it spans, in window coordinates. |
| 1271–1291 | 21 | — | &self | 4 | 3 | `index_for_position` | — |

<a id="f15-at-1307"></a>

#### `impl EditorBlockLayout` — lines 1307–1311 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1308–1310 | 3 | — | &self | 0 | 0 | `block` | — |

<a id="f15-at-1369"></a>

#### `impl PendingEditorBlockLayout` — lines 1369–1379 · 11 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1370–1378 | 9 | — | — | 0 | 0 | `text` | A row that is one run of text: one layout, no cells. Every row except a rendered Markdown |

<a id="f15-at-1498"></a>

#### `impl EditorTableMetricsCache` — lines 1498–1530 · 33 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1499–1511 | 13 | — | &self | 0 | 2 | `get` | — |
| 1513–1529 | 17 | — | &mut self | 1 | 1 | `insert` | — |

<a id="f15-at-1532"></a>

#### `impl EditorPreparedBlockCache` — lines 1532–1602 · 71 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1533–1536 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1538–1576 | 39 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1578–1584 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1586–1601 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f15-at-1604"></a>

#### `impl EditorShapedLineCache` — lines 1604–1671 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1605–1608 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1610–1645 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1647–1653 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1655–1670 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f15-at-1673"></a>

#### `impl EditorNumberShapeCache` — lines 1673–1740 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1674–1677 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1679–1714 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1716–1722 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1724–1739 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f15-at-1765"></a>

#### `impl EditorSurface` — lines 1765–1857 · 93 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1766–1783 | 18 | — | — | 0 | 1 | `new` | — |
| 1785–1795 | 11 | — | &mut self | 1 | 2 | `projection_generation` | — |
| 1797–1817 | 21 | — | &mut self | 1 | 1 | `typography_generation` | — |
| 1819–1856 | 38 | — | &mut self | 2 | 2 | `editor_text_metrics` | — |

<a id="f15-at-1872"></a>

#### `impl Render for ControlTooltip` — lines 1872–1886 · 15 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1873–1885 | 13 | — | &mut self | 0 | 0 | `render` | — |

<a id="f15-at-1919"></a>

#### `impl Render for TtsRenderQueueTooltip` — lines 1919–1941 · 23 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1920–1940 | 21 | — | &mut self | 1 | 1 | `render` | — |

<a id="f15-at-2479"></a>

#### `impl WorkspaceWindow` — lines 2479–24950 · 22472 lines · 553 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2480–2875 | 396 | pub | — | 16 | 7 | `new` | 1 await |
| 2877–3196 | 320 | — | &mut self | 44 | 4 | `tick` | — |
| 3198–3201 | 4 | — | &mut self | 0 | 0 | `reset_caret_blink` | — |
| 3203–3208 | 6 | — | &mut self | 0 | 0 | `show_notice` | — |
| 3210–3243 | 34 | — | &mut self | 1 | 6 | `confirm_code_copy` | 1 await · Put `COPIED` on the code block that was just copied, and take it off again on its own. |
| 3245–3259 | 15 | — | &mut self | 0 | 0 | `show_find_event` | Put a message on the find bar's own event line for [`FIND_EVENT_TTL`]. |
| 3261–3288 | 28 | — | &mut self | 2 | 6 | `drain_open_requests` | Route file-open requests delivered by the operating system. |
| 3290–3338 | 49 | — | &mut self | 5 | 4 | `spawn_import_external_paths` | Import external paths into the live managed workspace without taking a second vault lock. |
| 3340–3346 | 7 | — | &self | 0 | 1 | `file_id_for_document` | The file a document belongs to, for navigation back to the spoken note. |
| 3348–3379 | 32 | — | &mut self | 1 | 1 | `reveal_spoken_document` | Put the reader in front of the note Read Aloud is speaking. |
| 3381–3390 | 10 | — | &self | 0 | 1 | `vault_display_name` | The vault's folder name, for the media session's album line. |
| 3392–3430 | 39 | — | &mut self | 9 | 4 | `drain_media_session_events` | Apply the transport commands the OS media session delivered since the last frame. |
| 3432–3489 | 58 | — | &self | 4 | 3 | `sync_media_session` | Mirror the read-aloud state into the OS media session. |
| 3491–3499 | 9 | — | &self | 0 | 0 | `active_document_file_name` | Full file name -- extension included -- of the document a plugin transform would run against. |
| 3501–3955 | 455 | — | &mut self | 58 | 7 | `apply_event` | — |
| 3957–4029 | 73 | — | &mut self | 8 | 3 | `apply_reconciled_vault` | — |
| 4031–4047 | 17 | — | &self | 1 | 3 | `request_external_observation` | — |
| 4049–4072 | 24 | — | &self | 0 | 1 | `revalidate_active_document_on_activation` | Re-check the open document against disk when this window regains focus. |
| 4074–4122 | 49 | — | &mut self | 4 | 3 | `reload_document_preserving_view` | — |
| 4124–4158 | 35 | — | &self | 9 | 3 | `revalidate_loaded_documents_from_hints` | — |
| 4160–4253 | 94 | — | &mut self | 13 | 7 | `handle_external_deltas` | — |
| 4255–4466 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | — |
| 4468–4505 | 38 | — | &self | 2 | 4 | `expected_search_index_files` | — |
| 4507–4735 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | — |
| 4737–4772 | 36 | — | &mut self | 2 | 5 | `ensure_note_loaded` | — |
| 4774–4824 | 51 | — | &mut self | 6 | 2 | `navigate_to_file` | — |
| 4826–4829 | 4 | — | &mut self | 0 | 0 | `spawn_open_note` | — |
| 4831–4843 | 13 | — | &mut self | 0 | 0 | `open_empty_tab` | — |
| 4845–4876 | 32 | — | &mut self | 4 | 2 | `activate_tab_flow` | — |
| 4878–4916 | 39 | — | &mut self | 4 | 2 | `navigate_history` | — |
| 4918–4949 | 32 | — | &mut self | 3 | 2 | `capture_active_view_state` | — |
| 4951–5004 | 54 | — | &mut self | 5 | 1 | `capture_live_view_state_if_changed` | — |
| 5006–5054 | 49 | — | &mut self | 1 | 2 | `restore_active_view_state` | — |
| 5056–5086 | 31 | — | &mut self | 5 | 2 | `on_tree_click` | — |
| 5088–5101 | 14 | — | &mut self | 2 | 1 | `toggle_tree_folder` | — |
| 5103–5118 | 16 | — | &mut self | 3 | 2 | `on_tree_double_click` | — |
| 5120–5126 | 7 | — | &mut self | 0 | 0 | `open_context_menu` | — |
| 5128–5142 | 15 | — | &mut self | 1 | 1 | `open_tree_context_menu` | — |
| 5144–5175 | 32 | — | &mut self | 3 | 3 | `toggle_task_checkbox_at` | — |
| 5177–5216 | 40 | — | &mut self | 6 | 5 | `begin_editor_selection` | — |
| 5218–5255 | 38 | — | &mut self | 6 | 3 | `begin_editor_click_selection` | — |
| 5257–5279 | 23 | — | &mut self | 3 | 1 | `extend_editor_selection` | — |
| 5281–5284 | 4 | — | &mut self | 0 | 0 | `end_editor_selection` | — |
| 5286–5295 | 10 | — | &self | 0 | 0 | `editor_drag_autoscroll_velocity` | Signed pixels per autoscroll tick for a pointer at `pointer_y`, or `None` while the pointer |
| 5297–5336 | 40 | — | &mut self | 3 | 5 | `update_editor_drag_autoscroll` | 1 await · Start, retarget or stop the edge-autoscroll that belongs to the current drag-selection. |
| 5338–5372 | 35 | — | &mut self | 3 | 1 | `tick_editor_drag_autoscroll` | One autoscroll tick. Returns whether the task should keep running. |
| 5374–5376 | 3 | — | &mut self | 0 | 0 | `stop_editor_drag_autoscroll` | — |
| 5378–5397 | 20 | — | &mut self | 0 | 2 | `extend_editor_selection_to_pointer` | Extend the drag-selection to the row under `pointer`, falling back to the closest painted row |
| 5399–5710 | 312 | — | &mut self | 53 | 5 | `on_key_down` | — |
| 5712–5730 | 19 | — | &self | 0 | 0 | `editor_accepts_platform_input` | — |
| 5732–5739 | 8 | — | &mut self | 1 | 1 | `finish_ime_composition` | — |
| 5741–5757 | 17 | — | &mut self | 2 | 1 | `rebase_spellcheck_cache_after_edit` | — |
| 5759–5783 | 25 | — | &mut self | 0 | 0 | `platform_edit_applied` | — |
| 5785–5802 | 18 | — | &mut self | 1 | 1 | `capture_edit_scroll_anchor` | Remember the content the viewport's top edge is over, so the next frame can put it back. |
| 5804–5821 | 18 | — | &mut self | 1 | 1 | `sync_reveal_to_active_cursor` | — |
| 5823–5843 | 21 | — | &mut self | 0 | 1 | `queue_active_caret_reveal_after_layout` | — |
| 5845–5852 | 8 | — | &mut self | 0 | 0 | `cancel_pending_caret_reveal` | — |
| 5854–5893 | 40 | — | &self | 1 | 1 | `active_caret_is_far_offscreen` | — |
| 5895–5939 | 45 | — | &mut self | 4 | 7 | `animate_far_offscreen_enter_to_caret` | 1 await |
| 5941–5951 | 11 | — | &mut self | 0 | 0 | `ensure_active_caret_visible` | Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready |
| 5953–5961 | 9 | — | &mut self | 0 | 0 | `ensure_active_caret_visible_after_edit` | Deferred finish for an edit-driven reveal. |
| 5963–6064 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | — |
| 6066–6139 | 74 | — | &mut self | 4 | 4 | `move_vertical_caret_visual` | Move the caret by one *shaped visual row*, rather than one source line. The cache is |
| 6141–6157 | 17 | — | &mut self | 2 | 3 | `begin_rename_selected` | — |
| 6159–6198 | 40 | — | &mut self | 3 | 2 | `begin_rename_on` | — |
| 6200–6322 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | — |
| 6324–6333 | 10 | — | &self | 0 | 1 | `copy_rename_selection` | — |
| 6335–6345 | 11 | — | &mut self | 0 | 3 | `cut_rename_selection` | — |
| 6347–6357 | 11 | — | &mut self | 0 | 1 | `paste_rename_clipboard` | — |
| 6359–6366 | 8 | — | &mut self | 0 | 1 | `select_all_rename` | — |
| 6368–6404 | 37 | — | &self | 6 | 7 | `default_rename_stem` | — |
| 6406–6436 | 31 | — | &mut self | 2 | 1 | `focus_editor_body_start` | Put the caret at the start of the note body and bring the viewport with it. |
| 6438–6532 | 95 | — | &mut self | 10 | 2 | `commit_rename` | — |
| 6534–6607 | 74 | — | &mut self | 6 | 5 | `begin_file_operation` | — |
| 6609–6623 | 15 | — | &mut self | 2 | 2 | `advance_pending_file_operation` | — |
| 6625–6635 | 11 | — | &mut self | 1 | 1 | `cancel_pending_file_operation_for` | — |
| 6637–6656 | 20 | — | &mut self | 0 | 1 | `arm_pending_rename_preview` | Arm the optimistic name a rename shows until its reconcile lands. |
| 6658–6771 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | — |
| 6773–6786 | 14 | — | &mut self | 1 | 5 | `begin_move` | 1 await |
| 6788–6826 | 39 | — | &mut self | 3 | 3 | `finish_move_destination` | — |
| 6828–6849 | 22 | — | &mut self | 0 | 1 | `begin_trash` | — |
| 6851–6866 | 16 | — | &mut self | 1 | 2 | `reveal_in_file_manager` | — |
| 6868–6877 | 10 | — | &mut self | 0 | 0 | `on_rename_selected` | — |
| 6879–6890 | 12 | — | &mut self | 3 | 1 | `handle_search_key` | — |
| 6892–6962 | 71 | — | &mut self | 14 | 2 | `handle_global_search_key` | — |
| 6964–6966 | 3 | — | &self | 0 | 0 | `vault_switcher_accepts_platform_input` | — |
| 6968–6974 | 7 | — | &self | 1 | 1 | `normalized_vault_switcher_utf16_range` | — |
| 6976–6988 | 13 | — | &self | 1 | 2 | `vault_switcher_caret_utf16` | — |
| 6990–6997 | 8 | — | &mut self | 0 | 0 | `set_vault_switcher_selection` | — |
| 6999–7046 | 48 | — | &mut self | 4 | 2 | `replace_vault_switcher_text` | — |
| 7048–7142 | 95 | — | &mut self | 16 | 9 | `handle_vault_switcher_key` | — |
| 7144–7146 | 3 | — | &self | 0 | 0 | `search_accepts_platform_input` | — |
| 7148–7157 | 10 | — | &self | 0 | 0 | `search_captures_keyboard` | Whether the search surface currently owns the keyboard. |
| 7159–7165 | 7 | — | &self | 1 | 1 | `normalized_search_input_utf16_range` | — |
| 7167–7179 | 13 | — | &self | 1 | 2 | `search_input_caret_utf16` | — |
| 7181–7188 | 8 | — | &mut self | 0 | 0 | `set_search_input_selection` | — |
| 7190–7213 | 24 | — | &self | 2 | 2 | `search_input_utf16_for_point` | — |
| 7215–7256 | 42 | — | &mut self | 4 | 6 | `begin_search_input_pointer` | — |
| 7258–7265 | 8 | — | &self | 0 | 0 | `search_input_word_utf16` | The UTF-16 range of the word under `caret_utf16` in the sidebar search field. |
| 7267–7287 | 21 | — | &mut self | 2 | 1 | `update_search_input_drag` | Extend the sidebar search selection while the left button is held. |
| 7289–7291 | 3 | — | &mut self | 0 | 0 | `end_search_input_drag` | — |
| 7305–7311 | 7 | — | &self | 2 | 1 | `filter_field` | The field `target` names. |
| 7313–7318 | 6 | — | &mut self | 2 | 1 | `filter_field_mut` | — |
| 7320–7329 | 10 | — | &self | 0 | 1 | `active_filter_target` | Which filter owns the keyboard, if either. |
| 7331–7333 | 3 | — | &self | 0 | 0 | `filter_accepts_platform_input` | — |
| 7335–7345 | 11 | — | &self | 0 | 0 | `sidebar_filter_folded` | The sidebar filter's query in the one form both sidebar views compare against: trimmed and |
| 7347–7350 | 4 | — | &self | 0 | 0 | `filter_bounds_for` | Where `target`'s text was painted, for point-to-offset mapping. |
| 7352–7386 | 35 | — | &self | 2 | 2 | `filter_utf16_for_point` | The UTF-16 offset under `point` in `target`'s field, by walking the query at the size it was |
| 7388–7403 | 16 | — | &mut self | 1 | 1 | `focus_filter` | Give one filter the keyboard and take it away from every other text surface. |
| 7405–7414 | 10 | — | &mut self | 1 | 1 | `release_filter_fields` | Take the keyboard away from both filter fields. |
| 7416–7457 | 42 | — | &mut self | 4 | 6 | `begin_filter_pointer` | — |
| 7459–7481 | 23 | — | &mut self | 2 | 1 | `update_filter_drag` | Extend `target`'s selection while the left button is held. |
| 7483–7485 | 3 | — | &mut self | 0 | 0 | `end_filter_drag` | — |
| 7487–7489 | 3 | — | &mut self | 0 | 0 | `move_filter_caret` | — |
| 7491–7494 | 4 | — | &mut self | 0 | 0 | `move_filter_caret_to_edge` | — |
| 7496–7508 | 13 | — | &mut self | 0 | 0 | `replace_filter_text` | — |
| 7510–7516 | 7 | — | &mut self | 1 | 1 | `delete_filter_text` | — |
| 7518–7525 | 8 | — | &mut self | 1 | 1 | `clear_filter` | The cross on the right of a field: empty it, keep the keyboard. |
| 7527–7576 | 50 | — | &mut self | 10 | 2 | `handle_filter_key` | — |
| 7578–7584 | 7 | — | &self | 0 | 1 | `copy_filter_selection` | — |
| 7586–7593 | 8 | — | &mut self | 0 | 1 | `cut_filter_selection` | — |
| 7595–7603 | 9 | — | &mut self | 1 | 1 | `paste_filter_clipboard` | — |
| 7605–7608 | 4 | — | &mut self | 0 | 0 | `select_all_filter` | — |
| 7610–7627 | 18 | — | &self | 1 | 3 | `search_input_adjacent_caret_utf16` | — |
| 7629–7653 | 25 | — | &mut self | 5 | 3 | `move_search_input_caret` | — |
| 7655–7670 | 16 | — | &mut self | 3 | 2 | `move_search_input_caret_to_edge` | — |
| 7672–7688 | 17 | — | &mut self | 3 | 2 | `search_query_mutated` | — |
| 7690–7700 | 11 | — | &mut self | 2 | 2 | `apply_search_input_history` | — |
| 7702–7753 | 52 | — | &mut self | 5 | 3 | `replace_search_input_text` | — |
| 7755–7773 | 19 | — | &mut self | 2 | 3 | `delete_search_input_text` | — |
| 7775–7885 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | — |
| 7887–7893 | 7 | — | &self | 3 | 1 | `current_search_len` | — |
| 7895–7914 | 20 | — | &mut self | 2 | 1 | `move_global_search_selection` | Move the sidebar search selection by `delta`, loading the page it lands on. |
| 7916–7935 | 20 | — | &mut self | 0 | 0 | `close_spotlight` | — |
| 7937–7947 | 11 | — | &mut self | 0 | 0 | `invalidate_search_dispatch` | — |
| 7949–7962 | 14 | — | &mut self | 3 | 2 | `search_as_typed` | — |
| 7964–7978 | 15 | — | &mut self | 3 | 2 | `accept_search_suggestion` | — |
| 7980–7996 | 17 | — | &mut self | 3 | 2 | `search_options_changed` | — |
| 7998–8003 | 6 | — | &mut self | 0 | 0 | `toggle_loose_search` | — |
| 8005–8008 | 4 | — | &mut self | 0 | 0 | `toggle_regex_search` | — |
| 8010–8013 | 4 | — | &mut self | 0 | 0 | `toggle_search_case` | — |
| 8015–8018 | 4 | — | &mut self | 0 | 0 | `toggle_search_whole_word` | — |
| 8020–8029 | 10 | — | &self | 0 | 0 | `is_temporary_workspace` | Whether this window's workspace is InkVault's managed Temporary-files workspace. |
| 8031–8067 | 37 | — | &self | 0 | 4 | `external_entry_statuses` | The managed external entries as `path -> (effective status, virtual display name)`. |
| 8069–8102 | 34 | — | &mut self | 4 | 2 | `reobserve_external_existence_if_stale` | Re-check that the mirrors and their external sources still exist, at most once per `floor`. |
| 8104–8110 | 7 | — | &self | 0 | 1 | `external_display_name_for_path` | — |
| 8112–8116 | 5 | — | &self | 0 | 0 | `display_name_for_path` | — |
| 8118–8129 | 12 | — | &self | 0 | 3 | `document_language_for_path` | — |
| 8131–8136 | 6 | — | &self | 0 | 1 | `display_name_for_search_path` | — |
| 8138–8148 | 11 | — | &self | 1 | 2 | `display_path_item_detail` | — |
| 8150–8185 | 36 | — | &mut self | 3 | 3 | `refresh_external_quick_open_items` | — |
| 8187–8337 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | — |
| 8339–8381 | 43 | — | &mut self | 5 | 2 | `refresh_global_search_fast` | — |
| 8383–8391 | 9 | — | &mut self | 0 | 0 | `enter_spotlight_scope` | — |
| 8393–8421 | 29 | — | &mut self | 0 | 1 | `enter_current_file_spotlight_scope` | — |
| 8423–8432 | 10 | — | &mut self | 0 | 0 | `leave_spotlight_scope` | — |
| 8434–8472 | 39 | — | &mut self | 11 | 2 | `execute_spotlight_command` | — |
| 8474–8586 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | — |
| 8588–8637 | 50 | — | &mut self | 3 | 3 | `apply_pending_search_jump` | — |
| 8639–8768 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | — |
| 8770–8908 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | — |
| 8910–8955 | 46 | — | &mut self | 3 | 2 | `maybe_dispatch_search_highlights` | — |
| 8957–8984 | 28 | — | &mut self | 2 | 1 | `apply_search_highlight_result` | — |
| 8986–8994 | 9 | — | &mut self | 0 | 0 | `clear_spellcheck_pass` | Forget the last spell-check pass: its misspelled ranges and the corrections it warmed. |
| 8996–9056 | 61 | — | &mut self | 5 | 2 | `maybe_dispatch_spellcheck` | — |
| 9058–9099 | 42 | — | &mut self | 5 | 2 | `apply_spellcheck_result` | — |
| 9101–9115 | 15 | — | &self | 0 | 0 | `active_caret_popup_anchor` | — |
| 9117–9157 | 41 | — | &self | 3 | 2 | `spell_suggestion_request_at` | Build a suggestion request for the misspelled range containing `offset`. |
| 9159–9191 | 33 | — | &mut self | 1 | 1 | `request_spell_suggestions` | — |
| 9193–9226 | 34 | — | &mut self | 1 | 1 | `request_context_menu_spelling` | Attach the corrections for the misspelled word under the pointer to the open editor context |
| 9228–9235 | 8 | — | &mut self | 0 | 0 | `apply_spell_suggestion_result` | Route one worker answer to the surface that asked for it. |
| 9237–9291 | 55 | — | &mut self | 5 | 3 | `apply_spell_popup_result` | Deliver a suggestion answer to the caret-anchored `Alt+Enter` popup. |
| 9293–9311 | 19 | — | &mut self | 0 | 1 | `apply_selected_spell_suggestion` | — |
| 9313–9334 | 22 | — | &mut self | 0 | 1 | `apply_context_menu_spelling` | Apply one correction chosen from the editor's right-click menu. |
| 9336–9375 | 40 | — | &mut self | 4 | 1 | `replace_spelling` | Replace `word` at `source_range` with `replacement`, refusing a stale target. |
| 9377–9410 | 34 | — | &mut self | 7 | 3 | `handle_spell_suggestion_key` | — |
| 9412–9421 | 10 | — | &mut self | 0 | 0 | `clear_search_highlights` | — |
| 9423–9432 | 10 | — | &mut self | 0 | 0 | `open_find_in_file` | — |
| 9434–9445 | 12 | — | &mut self | 0 | 0 | `open_find_replace` | `Cmd+Alt+F`: open the bar with the replace row expanded. |
| 9447–9453 | 7 | — | &mut self | 1 | 1 | `toggle_find_replace_row` | — |
| 9455–9465 | 11 | — | &mut self | 1 | 1 | `close_find_in_file` | — |
| 9467–9480 | 14 | — | &mut self | 0 | 0 | `find_query_mutated` | A query edit invalidates the match set. A replacement edit does not: the replacement text |
| 9482–9537 | 56 | — | &mut self | 14 | 4 | `handle_find_key` | — |
| 9539–9569 | 31 | — | &mut self | 1 | 1 | `replace_active_find_match` | Replace the active match with the replacement text, as one undoable step. |
| 9571–9628 | 58 | — | &mut self | 5 | 2 | `replace_active_find_match_and_navigate` | Replace the active match and step to the neighbouring one. |
| 9630–9635 | 6 | — | &self | 0 | 0 | `caret_offset_after_edit` | The active document's caret offset, for anchoring a reveal on the text an edit just wrote. |
| 9637–9659 | 23 | — | &mut self | 2 | 1 | `replace_all_find_matches` | Replace every match in the current match set, as one undoable step. |
| 9661–9684 | 24 | — | &self | 0 | 1 | `find_replacement_edits` | The edits that applying the replacement template to `ranges` would produce. |
| 9686–9788 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | Apply the replacement template to `ranges` as one transaction on the active document, |
| 9790–9794 | 5 | — | &self | 0 | 0 | `find_accepts_platform_input` | Whether a keystroke or a paste in this bar belongs to the find fields rather than the note. |
| 9796–9816 | 21 | — | &self | 0 | 0 | `find_match_set_is_live_for` | Whether the find bar's match set is still a statement about the note on screen. |
| 9818–9828 | 11 | — | &self | 0 | 1 | `find_match_set_is_live` | [`Self::find_match_set_is_live_for`] against the live document and revision. |
| 9830–9843 | 14 | — | &self | 1 | 2 | `live_find_matches` | The find bar's match set, but only while it is still a statement about the note on screen. |
| 9845–9859 | 15 | — | &mut self | 1 | 1 | `paste_find_clipboard` | Paste into whichever find field has focus. |
| 9861–9868 | 8 | — | &mut self | 0 | 1 | `copy_find_selection` | Copy the focused find field's selection, if any. |
| 9870–9882 | 13 | — | &mut self | 1 | 1 | `cut_find_selection` | Cut the focused find field's selection, if any. |
| 9884–9891 | 8 | — | &mut self | 1 | 1 | `select_all_find` | `Cmd+A` inside the find bar selects the focused field's text, never the note's. |
| 9893–9900 | 8 | — | &mut self | 1 | 1 | `insert_find_text` | Insert `text` at the focused find field's caret. |
| 9902–9925 | 24 | — | &mut self | 3 | 2 | `replace_find_text` | Platform text replacement (typing, paste, IME) into the focused find field. |
| 9927–9940 | 14 | — | &mut self | 1 | 1 | `set_find_options` | — |
| 9942–9975 | 34 | — | &mut self | 3 | 2 | `maybe_dispatch_find` | — |
| 9977–10039 | 63 | — | &mut self | 7 | 3 | `apply_find_result` | — |
| 10041–10063 | 23 | — | &self | 2 | 2 | `resolve_find_reveal_anchor` | Resolve a [`FindRevealAnchor`] against the match set that just arrived. |
| 10065–10078 | 14 | — | &mut self | 0 | 0 | `clear_find_results` | — |
| 10080–10130 | 51 | — | &mut self | 6 | 3 | `navigate_find_match` | Step the active match one position and show it. |
| 10132–10149 | 18 | — | &mut self | 1 | 1 | `reveal_find_match` | The `Find` control: show the match the counter already names. |
| 10151–10155 | 5 | — | &mut self | 0 | 0 | `toggle_find_bar_width` | Toggle the bar between its standard width and the full width of the editor. |
| 10157–10196 | 40 | — | &mut self | 1 | 1 | `scroll_to_active_find_match` | Bring the active match into view, and leave the viewport alone when it is already there. |
| 10198–10223 | 26 | — | &mut self | 1 | 1 | `reveal_editor_source_offset` | Bring `offset` into view, centred, unless the row it sits on is already on screen. |
| 10225–10246 | 22 | — | &self | 0 | 1 | `editor_source_line_is_on_screen` | Whether the block holding `source_line` is inside the editor viewport, whole. |
| 10248–10302 | 55 | — | &mut self | 6 | 4 | `open_link_at` | Activate the link under `offset`, returning whether there was a link there at all. |
| 10304–10317 | 14 | — | &mut self | 1 | 1 | `on_open_link` | — |
| 10319–10321 | 3 | — | &mut self | 0 | 0 | `on_find_in_file` | — |
| 10323–10336 | 14 | — | &mut self | 1 | 2 | `on_toggle_find_replace` | — |
| 10338–10340 | 3 | — | &mut self | 0 | 0 | `on_open_settings` | — |
| 10342–10349 | 8 | — | &mut self | 0 | 0 | `on_open_vault_manager` | — |
| 10351–10355 | 5 | — | &mut self | 1 | 1 | `on_zoom_in` | — |
| 10357–10361 | 5 | — | &mut self | 1 | 1 | `on_zoom_out` | — |
| 10363–10367 | 5 | — | &mut self | 1 | 1 | `on_zoom_reset` | — |
| 10369–10399 | 31 | — | &self | 0 | 0 | `zoom_shortcut_targets_editor` | Whether `Cmd`+`=` / `-` / `0` is meant for the note text rather than the application shell. |
| 10401–10409 | 9 | — | &mut self | 0 | 0 | `step_editor_font_size` | Resize the note text by `delta` points. |
| 10411–10426 | 16 | — | &mut self | 1 | 1 | `set_editor_font_size` | — |
| 10428–10447 | 20 | — | &mut self | 1 | 2 | `toggle_reading_mode` | — |
| 10449–10465 | 17 | — | &mut self | 1 | 2 | `toggle_show_markdown_source` | — |
| 10467–10488 | 22 | — | &mut self | 1 | 2 | `toggle_read_only_mode` | Turn the global read-only lock on or off. |
| 10490–10503 | 14 | — | &mut self | 1 | 2 | `toggle_editor_width_mode` | — |
| 10505–10516 | 12 | — | &self | 0 | 0 | `editor_is_read_only` | Whether the editor refuses every change right now. |
| 10518–10530 | 13 | — | — | 0 | 1 | `keystroke_attempts_edit` | — |
| 10532–10548 | 17 | — | &mut self | 2 | 3 | `show_read_only_edit_notice` | The alert shown when a change is refused because the editor is locked. |
| 10550–10558 | 9 | — | &mut self | 0 | 0 | `reset_minimap_for_navigation` | — |
| 10560–10582 | 23 | — | &mut self | 2 | 2 | `apply_minimap_result` | — |
| 10584–10663 | 80 | — | &mut self | 9 | 3 | `maybe_dispatch_minimap` | — |
| 10665–10671 | 7 | — | &self | 0 | 0 | `minimap_effective_max_columns` | — |
| 10673–10694 | 22 | — | &self | 4 | 4 | `minimap_should_reserve` | — |
| 10696–10774 | 79 | — | &self | 2 | 1 | `minimap_viewport_rows` | The minimap band's rows: `(the row the viewport starts at, how many rows the viewport shows)`. |
| 10776–10788 | 13 | — | &self | 0 | 2 | `minimap_scroll_progress` | The editor scrollbar's own progress -- `0.0` at the top of the note, `1.0` at its bottom. |
| 10790–10801 | 12 | — | &self | 0 | 0 | `minimap_bottom_padding_units` | The editor's own bottom padding, in editor body rows. |
| 10803–10821 | 19 | — | &mut self | 1 | 1 | `scroll_editor_to_source_line` | — |
| 10823–10844 | 22 | — | &mut self | 1 | 1 | `scroll_editor_to_list_offset` | Put `offset` at the top of the viewport, exactly — block and pixel offset into that block. |
| 10846–10874 | 29 | — | &mut self | 0 | 0 | `scroll_editor_to_source_line_centred` | Scroll so the hit lands in the middle of the viewport rather than at its top edge. |
| 10876–10901 | 26 | — | &self | 1 | 1 | `centred_scroll_row_offset` | How much the centred pull-up has to be shortened so the hit's own **row** lands in the middle. |
| 10903–10917 | 15 | — | &self | 1 | 1 | `centre_editor_list_on_top` | Pull the viewport up by half its own height, so the row at its top edge lands in the middle. |
| 10919–10961 | 43 | — | &self | 1 | 1 | `editor_row_offset_in_block` | How far the visual row holding `offset` sits below the top of the block it is in, in pixels. |
| 10963–10984 | 22 | — | &self | 1 | 1 | `editor_block_for_offset` | The block that presents the source byte `offset`, and the source line the list addresses it |
| 10986–10991 | 6 | — | &mut self | 0 | 0 | `sync_editor_top_anchor` | Re-read the viewport's top row after a scroll moved it behind the anchor's back. |
| 10993–11004 | 12 | — | &mut self | 0 | 0 | `cancel_editor_scroll_tween` | Drop any in-flight editor scroll animation. |
| 11006–11017 | 12 | — | &mut self | 0 | 0 | `request_animated_editor_scroll` | Queue an animated move of the editor viewport to `target_source_line`. |
| 11019–11046 | 28 | — | &mut self | 1 | 1 | `request_animated_editor_scroll_to_offset` | Queue an animated move that lands `target` at the top of the viewport, exactly. |
| 11048–11056 | 9 | — | &mut self | 0 | 0 | `request_animated_editor_scroll_centred` | Queue an animated move that lands `target_source_line` in the middle of the viewport, with |
| 11058–11075 | 18 | — | &mut self | 1 | 1 | `request_editor_scroll_tween` | — |
| 11077–11155 | 79 | — | &mut self | 8 | 8 | `start_pending_editor_scroll_tween` | 1 await · Start the tween queued by [`Self::request_animated_editor_scroll`], if there is one. |
| 11157–11183 | 27 | — | &mut self | 2 | 2 | `scroll_editor_from_minimap_wheel` | — |
| 11185–11251 | 67 | — | &mut self | 2 | 1 | `page_editor_viewport` | Move the editor by one page — the step a reader expects from `PageUp`/`PageDown`. |
| 11253–11269 | 17 | — | &self | 0 | 1 | `editor_page_row_height` | The height of one line of body text, in pixels. |
| 11271–11288 | 18 | — | &self | 0 | 0 | `editor_page_metric_row_height` | The settings-derived estimate of one line's height, in pixels. |
| 11290–11311 | 22 | — | &self | 3 | 2 | `editor_measured_row_height` | The most common height among the item boxes the previous frame painted, in pixels. |
| 11313–11316 | 4 | — | &self | 0 | 0 | `editor_page_overlap_px` | How much of the previous screen a page turn keeps on screen, in pixels. |
| 11318–11326 | 9 | — | &self | 0 | 0 | `editor_page_step_px` | One page, in pixels: the distance the viewport top travels on a page turn. |
| 11328–11358 | 31 | — | &self | 1 | 1 | `editor_page_path` | The straight pixel line this turn travels, or `None` when it has no measured travel to make. |
| 11360–11371 | 12 | — | &self | 0 | 2 | `editor_pointer_rows_are_current` | Whether `editor_pointer_rows` describes the screen the reader is looking at. |
| 11373–11409 | 37 | — | &self | 4 | 3 | `editor_page_target` | The position one page away in `direction` (`> 0` is down), or `None` when there is no move. |
| 11411–11437 | 27 | — | &self | 1 | 1 | `editor_page_down_target` | The page down target: one screen on from the reader, as a content distance. |
| 11439–11476 | 38 | — | &self | 2 | 2 | `editor_page_metric_target` | A page step in the line metric, for when there is no measured frame to step from. |
| 11478–11494 | 17 | — | &self | 1 | 3 | `editor_page_base_line` | The source line the viewport top is on, for a step that has no measured frame to read. |
| 11496–11505 | 10 | — | &self | 0 | 2 | `editor_page_anchor_is_current` | Whether the last remembered page position is where the reader is. |
| 11507–11523 | 17 | — | &self | 1 | 1 | `editor_page_remembered_target` | The remembered position one page up, if the history still describes where the reader is. |
| 11525–11570 | 46 | — | &mut self | 6 | 3 | `record_editor_page_target` | Record where a page turn is taking the reader, so the way back is a position and not a guess. |
| 11572–11582 | 11 | — | &self | 0 | 1 | `editor_page_history_is_stale` | Whether the page history was built against geometry that no longer exists. |
| 11584–11601 | 18 | — | &mut self | 2 | 1 | `settle_editor_page_history` | Settle the page history once the turn in flight has landed. |
| 11603–11625 | 23 | — | &self | 2 | 1 | `editor_page_controls_enabled` | Which of the page controls can still move the viewport — the pair's enabled state. |
| 11627–11635 | 9 | — | &self | 0 | 0 | `minimap_band_scale` | The band's share of the panel, `H_slider / H_view`, from the one geometry the painter uses. |
| 11637–11650 | 14 | — | &self | 0 | 0 | `scrollbar_track_progress` | The scroll progress a press at `click_fraction` of a scrollbar-height column asks for. |
| 11652–11666 | 15 | — | &self | 0 | 0 | `minimap_band_geometry` | `(panel rows, the scrollbar's progress, band rows, map offset rows)` -- the one geometry. |
| 11668–11672 | 5 | — | &self | 0 | 1 | `minimap_total_rows` | — |
| 11674–11678 | 5 | — | &self | 0 | 1 | `minimap_pointer_ratio` | — |
| 11680–11734 | 55 | — | &mut self | 3 | 4 | `begin_minimap_gesture` | — |
| 11736–11780 | 45 | — | &mut self | 4 | 1 | `update_minimap_drag` | — |
| 11782–11796 | 15 | — | &mut self | 1 | 1 | `finish_minimap_gesture` | — |
| 11798–11807 | 10 | — | &self | 0 | 3 | `editor_is_historical_preview` | — |
| 11809–11836 | 28 | — | &self | 1 | 2 | `live_position_for_historical_offset` | — |
| 11838–11851 | 14 | — | &self | 2 | 2 | `current_editor_top_source_line` | — |
| 11853–11874 | 22 | — | &mut self | 2 | 2 | `maybe_autosave` | — |
| 11876–11925 | 50 | — | &mut self | 2 | 2 | `queue_save` | — |
| 11927–12205 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | — |
| 12207–12298 | 92 | — | &mut self | 9 | 4 | `request_vault_switch` | — |
| 12300–12314 | 15 | — | &mut self | 2 | 2 | `advance_pending_vault_switch` | — |
| 12316–12326 | 11 | — | &mut self | 1 | 1 | `cancel_pending_vault_switch_for` | — |
| 12328–12402 | 75 | — | &mut self | 4 | 7 | `spawn_workspace_switch` | 1 await |
| 12404–12417 | 14 | — | &mut self | 1 | 5 | `begin_open_vault` | 1 await |
| 12419–12421 | 3 | — | &mut self | 0 | 0 | `on_open_vault` | — |
| 12423–12443 | 21 | — | &mut self | 3 | 2 | `ensure_manual_tree_order_seeded` | — |
| 12445–12465 | 21 | — | &mut self | 3 | 2 | `ensure_manual_flat_file_order_seeded` | — |
| 12467–12505 | 39 | — | &mut self | 6 | 2 | `rewrite_vault_metadata_path_prefix` | — |
| 12507–12536 | 30 | — | &mut self | 3 | 2 | `remove_vault_metadata_path_prefix` | — |
| 12538–12590 | 53 | — | &mut self | 1 | 5 | `place_manual_tree_path_after` | — |
| 12592–12626 | 35 | — | &mut self | 2 | 3 | `place_manual_flat_file_path_after` | — |
| 12628–12654 | 27 | — | &mut self | 4 | 4 | `reconcile_manual_created_paths` | — |
| 12656–12668 | 13 | — | &mut self | 0 | 0 | `begin_tree_drag_candidate` | — |
| 12670–12686 | 17 | — | &mut self | 3 | 1 | `update_tree_drag` | — |
| 12688–12788 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | — |
| 12790–12798 | 9 | — | &mut self | 2 | 1 | `persist_vault_metadata` | — |
| 12800–12826 | 27 | — | &mut self | 0 | 3 | `persist_vault_presentation` | — |
| 12828–12838 | 11 | — | &mut self | 1 | 1 | `persist_app_settings` | — |
| 12840–12848 | 9 | — | &mut self | 1 | 1 | `set_sidebar_visible` | — |
| 12850–12865 | 16 | — | &mut self | 1 | 1 | `show_file_tree` | — |
| 12867–12873 | 7 | — | &mut self | 0 | 0 | `show_flat_files` | — |
| 12875–12899 | 25 | — | &mut self | 3 | 2 | `enter_sidebar_file_view` | What showing a file panel means for the list's scroll: follow centres, otherwise the reader's |
| 12901–12933 | 33 | — | &mut self | 4 | 3 | `set_sidebar_sort` | — |
| 12935–12937 | 3 | — | &mut self | 0 | 0 | `toggle_sidebar` | — |
| 12939–12946 | 8 | — | &mut self | 0 | 0 | `on_toggle_editor_focus` | — |
| 12948–12950 | 3 | — | &mut self | 0 | 0 | `on_toggle_sidebar` | — |
| 12952–12968 | 17 | — | &mut self | 1 | 1 | `toggle_vault_switcher` | — |
| 12970–13014 | 45 | — | &mut self | 2 | 5 | `begin_file_tooltip` | 1 await |
| 13016–13037 | 22 | — | &mut self | 1 | 1 | `attach_file_tooltip_preview` | Attach a hover preview to the tooltip `generation` belongs to. |
| 13039–13054 | 16 | — | &mut self | 2 | 1 | `end_file_tooltip` | — |
| 13056–13104 | 49 | — | &mut self | 0 | 4 | `begin_search_result_tooltip` | 1 await · Show the hover card for a sidebar search result. |
| 13106–13232 | 127 | — | &self | 8 | 5 | `render_file_tooltip_overlay` | — |
| 13234–13243 | 10 | — | &mut self | 1 | 1 | `close_vault_switcher` | — |
| 13245–13252 | 8 | — | &mut self | 0 | 0 | `open_known_vault` | — |
| 13254–13267 | 14 | — | &mut self | 0 | 4 | `open_vault_manager` | — |
| 13269–13294 | 26 | — | &mut self | 1 | 4 | `open_settings` | — |
| 13296–13302 | 7 | — | &mut self | 1 | 1 | `close_settings` | — |
| 13304–13307 | 4 | — | &mut self | 0 | 0 | `begin_sidebar_resize` | — |
| 13309–13319 | 11 | — | &self | 0 | 0 | `sidebar_resize_owns_cursor` | True while the sidebar resize affordance owns the pointer cursor: the pointer is inside the |
| 13321–13333 | 13 | — | &mut self | 2 | 1 | `update_sidebar_resize` | — |
| 13335–13342 | 8 | — | &mut self | 1 | 1 | `end_sidebar_resize` | — |
| 13344–13353 | 10 | — | &self | 0 | 0 | `right_pane_visible` | Whether the right pane is showing. |
| 13355–13357 | 3 | — | &mut self | 0 | 0 | `toggle_right_pane` | — |
| 13359–13377 | 19 | — | &mut self | 2 | 2 | `set_right_pane_visible` | — |
| 13379–13386 | 8 | — | &mut self | 0 | 0 | `request_outline_center` | Ask the outline to bring the caret's heading into the middle of the pane. |
| 13388–13402 | 15 | — | &mut self | 1 | 1 | `set_right_pane_mode` | Switch the pane's mode. |
| 13404–13412 | 9 | — | &mut self | 0 | 0 | `begin_right_pane_resize` | — |
| 13414–13418 | 5 | — | &self | 0 | 0 | `right_pane_resize_owns_cursor` | See `sidebar_resize_owns_cursor` — the pane's band straddles the seam, so half of it lies over |
| 13420–13434 | 15 | — | &mut self | 2 | 1 | `update_right_pane_resize` | — |
| 13436–13444 | 9 | — | &mut self | 1 | 1 | `end_right_pane_resize` | — |
| 13446–13456 | 11 | — | &self | 0 | 0 | `editor_scrollbar_row_height` | The row height the editor's scrollbar geometry is expressed in. |
| 13458–13470 | 13 | — | &self | 0 | 0 | `editor_block_line_height` | One source line of `block_index` as that block **really paints it**, in pixels. |
| 13472–13483 | 12 | — | &self | 0 | 1 | `editor_block_line_metric` | The line height the scrollbar's two directions must agree on for `block_index`: the block's |
| 13485–13494 | 10 | — | &self | 0 | 1 | `editor_scroll_owned_by_hand` | Whether a hand is dragging the editor's scroll right now — the editor's own thumb, or the |
| 13496–13503 | 8 | — | &self | 1 | 2 | `editor_position_authority` | Which source should name the editor viewport's top in this frame's scrollbar geometry. |
| 13505–13567 | 63 | — | &self | 3 | 4 | `editor_scrollbar_units` | — |
| 13569–13648 | 80 | — | &self | 8 | 3 | `editor_scrollbar_observed_units` | — |
| 13650–13732 | 83 | — | &self | 3 | 3 | `editor_scrollbar_target_offset` | — |
| 13734–13879 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | Returns `(origin_y, viewport_height, visible_fraction, progress)`. |
| 13881–13903 | 23 | — | &mut self | 0 | 1 | `begin_scrollbar_drag` | — |
| 13905–13935 | 31 | — | &mut self | 1 | 2 | `jump_scrollbar_from_pointer` | A press on the empty scrollbar track goes to the clicked position, animated through the |
| 13937–13966 | 30 | — | &mut self | 4 | 2 | `arm_scrollbar_drag` | Record that the pointer now owns the thumb, and tell the surface it is being dragged. |
| 13968–14042 | 75 | — | &mut self | 7 | 3 | `apply_scrollbar_progress` | Move the surface `kind` scrolls to `target_progress` (0.0 is the top, 1.0 the bottom). |
| 14044–14101 | 58 | — | &mut self | 3 | 6 | `animate_editor_scroll_to_progress` | 1 await · Travel the editor to `target_progress` through the editor's own scroll tween. |
| 14103–14132 | 30 | — | &mut self | 2 | 1 | `update_scrollbar_drag` | — |
| 14134–14145 | 12 | — | &mut self | 4 | 1 | `end_scrollbar_drag` | — |
| 14147–14219 | 73 | — | &self | 4 | 4 | `render_scrollbar` | — |
| 14220–14247 | 28 | — | &mut self | 1 | 1 | `on_quick_open` | — |
| 14248–14271 | 24 | — | &mut self | 1 | 1 | `activate_global_search` | — |
| 14273–14275 | 3 | — | &mut self | 0 | 0 | `on_search_all` | — |
| 14276–14316 | 41 | — | &mut self | 3 | 4 | `spawn_external_export_target` | — |
| 14318–14321 | 4 | — | &mut self | 0 | 0 | `spawn_external_export` | — |
| 14323–14375 | 53 | — | &mut self | 6 | 8 | `on_save_note` | 1 await |
| 14377–14384 | 8 | — | &mut self | 1 | 2 | `on_undo` | — |
| 14385–14392 | 8 | — | &mut self | 1 | 2 | `on_redo` | — |
| 14394–14402 | 9 | — | &self | 0 | 0 | `formatting_targets_editor` | — |
| 14404–14427 | 24 | — | &self | 1 | 2 | `markdown_formatting_document` | The document a Markdown formatting command may edit, if there is one. |
| 14429–14451 | 23 | — | &mut self | 2 | 3 | `apply_markdown_wrap` | — |
| 14453–14478 | 26 | — | &mut self | 2 | 3 | `apply_markdown_separator` | `Cmd+Alt+H`: insert a thematic break as its own paragraph, with a blank line above and |
| 14480–14502 | 23 | — | &mut self | 2 | 3 | `apply_markdown_heading` | — |
| 14504–14531 | 28 | — | &mut self | 2 | 3 | `apply_markdown_code_block` | `Cmd+§`: fence the selection, or the current line when nothing is selected. |
| 14533–14535 | 3 | — | &mut self | 0 | 0 | `on_toggle_bold` | — |
| 14537–14539 | 3 | — | &mut self | 0 | 0 | `on_toggle_italic` | — |
| 14541–14548 | 8 | — | &mut self | 0 | 0 | `on_toggle_strikethrough` | — |
| 14550–14557 | 8 | — | &mut self | 0 | 0 | `on_toggle_inline_code` | — |
| 14559–14566 | 8 | — | &mut self | 0 | 0 | `on_toggle_code_block` | — |
| 14568–14570 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_1` | — |
| 14572–14574 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_2` | — |
| 14576–14578 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_3` | — |
| 14580–14582 | 3 | — | &mut self | 0 | 0 | `on_insert_separator` | — |
| 14583–14600 | 18 | — | &mut self | 1 | 1 | `copy_editor_selection` | — |
| 14602–14630 | 29 | — | &mut self | 2 | 1 | `cut_editor_selection` | — |
| 14632–14641 | 10 | — | &self | 1 | 1 | `vault_switcher_selected_text` | — |
| 14643–14649 | 7 | — | &self | 0 | 1 | `copy_vault_switcher_selection` | — |
| 14651–14661 | 11 | — | &mut self | 0 | 1 | `cut_vault_switcher_selection` | — |
| 14663–14671 | 9 | — | &mut self | 1 | 1 | `paste_vault_switcher_clipboard` | — |
| 14673–14679 | 7 | — | &mut self | 0 | 0 | `select_all_vault_switcher` | — |
| 14681–14689 | 9 | — | &self | 1 | 1 | `search_input_selected_text` | — |
| 14691–14697 | 7 | — | &self | 0 | 1 | `copy_search_input_selection` | — |
| 14699–14705 | 7 | — | &mut self | 0 | 1 | `cut_search_input_selection` | — |
| 14707–14713 | 7 | — | &mut self | 0 | 1 | `paste_search_input_clipboard` | — |
| 14715–14721 | 7 | — | &mut self | 0 | 0 | `select_all_search_input` | — |
| 14723–14733 | 11 | — | &mut self | 0 | 0 | `paste_editor_clipboard` | Standard paste: insert the clipboard's rich flavour as Markdown where the platform can read |
| 14735–14738 | 4 | — | &mut self | 0 | 0 | `paste_editor_clipboard_literal` | `Shift+Cmd+V`: the escape hatch that skips conversion entirely. |
| 14740–14774 | 35 | — | &mut self | 3 | 2 | `paste_editor_clipboard_inner` | — |
| 14776–14791 | 16 | — | &mut self | 1 | 1 | `select_all_editor` | — |
| 14793–14810 | 18 | — | &mut self | 6 | 6 | `on_copy` | — |
| 14811–14828 | 18 | — | &mut self | 6 | 6 | `on_cut` | — |
| 14829–14846 | 18 | — | &mut self | 6 | 6 | `on_paste` | — |
| 14847–14867 | 21 | — | &mut self | 6 | 6 | `on_paste_plain_text` | `Shift+Cmd+V`. Every input surface pastes literally here: the escape hatch is about the |
| 14868–14887 | 20 | — | &mut self | 6 | 6 | `on_select_all` | — |
| 14888–14938 | 51 | — | &mut self | 7 | 5 | `edit_history` | — |
| 14939–14956 | 18 | — | &mut self | 1 | 1 | `request_close_other_tabs` | Close the tabs "Close Others" would close, keeping `anchor`. |
| 14958–14968 | 11 | — | &mut self | 0 | 1 | `request_close_tabs_to_the_right` | Close the tabs "Close to the Right" would close, starting after `anchor`. |
| 14970–15008 | 39 | — | &mut self | 5 | 3 | `request_close_tabs` | Run a bulk close through [`Self::request_close_tab`] once per candidate. |
| 15010–15026 | 17 | — | &mut self | 2 | 2 | `toggle_tab_lock` | Flip one tab's lock and persist the strip. |
| 15028–15048 | 21 | — | &mut self | 3 | 1 | `set_tab_color` | Set or clear one tab's colour label and persist the strip. |
| 15050–15068 | 19 | — | &mut self | 2 | 2 | `move_tab_by` | Move one tab one slot left (`delta < 0`) or right. |
| 15070–15119 | 50 | — | &mut self | 7 | 5 | `request_close_tab` | — |
| 15121–15142 | 22 | — | &mut self | 2 | 4 | `close_pending_tabs_for_document` | — |
| 15144–15149 | 6 | — | &mut self | 0 | 1 | `on_close_tab` | — |
| 15151–15153 | 3 | — | &mut self | 0 | 0 | `on_next_tab` | — |
| 15155–15157 | 3 | — | &mut self | 0 | 0 | `on_previous_tab` | — |
| 15159–15173 | 15 | — | &mut self | 1 | 1 | `cycle_tab` | Focus the neighbouring tab in the strip. |
| 15175–15179 | 5 | — | &mut self | 0 | 0 | `on_new_note` | — |
| 15180–15184 | 5 | — | &mut self | 0 | 0 | `on_new_folder` | — |
| 15185–15189 | 5 | — | &self | 0 | 0 | `spawn_create` | — |
| 15191–15199 | 9 | — | &self | 1 | 1 | `context_create_parent` | — |
| 15201–15278 | 78 | — | &self | 9 | 7 | `spawn_create_with_parent` | — |
| 15280–15308 | 29 | — | &mut self | 5 | 3 | `keep_mine` | — |
| 15310–15312 | 3 | — | &mut self | 0 | 0 | `on_keep_mine` | — |
| 15314–15337 | 24 | — | &mut self | 2 | 3 | `reload_disk` | — |
| 15339–15341 | 3 | — | &mut self | 0 | 0 | `on_reload_disk` | — |
| 15343–15375 | 33 | — | &mut self | 3 | 6 | `save_copy` | 1 await |
| 15377–15379 | 3 | — | &mut self | 0 | 0 | `on_save_copy` | — |
| 15381–15409 | 29 | — | &mut self | 5 | 2 | `close_tab` | — |
| 15411–15419 | 9 | — | &mut self | 1 | 1 | `prune_unreferenced_clean_documents` | — |
| 15421–15442 | 22 | — | &mut self | 0 | 3 | `sync_session_model` | — |
| 15444–15451 | 8 | — | &mut self | 2 | 1 | `schedule_session_write` | — |
| 15453–15461 | 9 | — | &mut self | 0 | 0 | `mark_session_dirty` | — |
| 15463–15522 | 60 | — | &mut self | 10 | 5 | `maybe_persist_session` | — |
| 15524–15533 | 10 | — | &mut self | 2 | 1 | `schedule_decorations_write` | — |
| 15535–15537 | 3 | — | &mut self | 0 | 0 | `mark_decorations_dirty` | — |
| 15539–15597 | 59 | — | &mut self | 10 | 5 | `maybe_persist_decorations` | — |
| 15599–15612 | 14 | — | &mut self | 1 | 1 | `set_tree_label` | — |
| 15614–15647 | 34 | — | &mut self | 2 | 1 | `sync_tree_list_rows` | — |
| 15649–15681 | 33 | — | &mut self | 2 | 1 | `sync_flat_list_rows` | — |
| 15683–15708 | 26 | — | &mut self | 3 | 3 | `expand_tree_ancestors_for_file` | — |
| 15710–15730 | 21 | — | &mut self | 2 | 1 | `request_sidebar_reveal_for_active_file` | — |
| 15732–15759 | 28 | — | &mut self | 1 | 1 | `disable_sidebar_follow_for_manual_scroll` | A wheel or a scrollbar drag over the file list is the reader taking the scroll back. |
| 15761–15776 | 16 | — | &mut self | 1 | 1 | `apply_deferred_session_dirty` | Perform a session capture+persist a scroll handler queued instead of performing. |
| 15778–15826 | 49 | — | &mut self | 2 | 5 | `install_sidebar_scroll_handlers` | Watch the two file lists for a scroll the reader performed. |
| 15828–15849 | 22 | — | &mut self | 3 | 3 | `toggle_sidebar_follow_active` | — |
| 15851–15871 | 21 | — | &mut self | 3 | 3 | `reveal_pending_tree_file` | — |
| 15873–15889 | 17 | — | &mut self | 3 | 3 | `reveal_pending_flat_file` | — |
| 15891–15904 | 14 | — | &self | 1 | 2 | `flat_row_height` | The painted height of one flat-list row in the mode the settings currently select. |
| 15906–15995 | 90 | — | &mut self | 9 | 5 | `request_flat_previews` | 1 await · Keep the two-line flat list's preview cache warm for the rows on and near the screen. |
| 15997–16009 | 13 | — | &mut self | 1 | 2 | `restore_pending_tree_scroll` | — |
| 16011–16023 | 13 | — | &mut self | 1 | 2 | `restore_pending_flat_scroll` | — |
| 16025–16070 | 46 | — | &mut self | 5 | 3 | `capture_sidebar_view_state_model` | — |
| 16072–16084 | 13 | — | &mut self | 2 | 2 | `capture_sidebar_view_state_if_changed` | — |
| 16086–16093 | 8 | — | &self | 0 | 2 | `document_id_for_relative_path` | — |
| 16095–16109 | 15 | — | &self | 2 | 3 | `spawn_external_reconcile` | — |
| 16111–16147 | 37 | — | &mut self | 2 | 3 | `detach_removed_external_document` | — |
| 16149–16188 | 40 | — | &mut self | 4 | 3 | `remove_external_entry_now` | — |
| 16190–16211 | 22 | — | &mut self | 1 | 2 | `request_remove_external_entry` | — |
| 16213–16222 | 10 | — | &mut self | 1 | 2 | `cancel_external_close_prompt` | — |
| 16224–16246 | 23 | — | &mut self | 3 | 2 | `discard_external_close_prompt` | — |
| 16248–16264 | 17 | — | &self | 3 | 2 | `managed_mirror_forced_base` | — |
| 16266–16269 | 4 | — | &mut self | 0 | 0 | `queue_managed_mirror_flush` | — |
| 16271–16281 | 11 | — | &mut self | 1 | 1 | `begin_external_remove_export` | — |
| 16283–16377 | 95 | — | &mut self | 13 | 6 | `confirm_external_close_save` | 1 await |
| 16379–16901 | 523 | — | &mut self | 28 | 11 | `render_tree` | — |
| 16903–17397 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | — |
| 17399–17408 | 10 | — | &self | 0 | 2 | `ordered_activity_rail_system_keys` | — |
| 17410–17436 | 27 | — | &self | 0 | 2 | `ordered_activity_rail_plugin_commands` | — |
| 17438–17442 | 5 | — | &self | 0 | 2 | `activity_rail_insertion_line_for` | — |
| 17444–17450 | 7 | — | &mut self | 0 | 0 | `begin_activity_rail_drag` | — |
| 17452–17468 | 17 | — | &mut self | 3 | 1 | `update_activity_rail_drag` | — |
| 17470–17496 | 27 | — | &mut self | 3 | 1 | `finish_activity_rail_gesture` | Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on |
| 17498–17524 | 27 | — | &mut self | 6 | 2 | `reorder_activity_rail_item` | — |
| 17526–17540 | 15 | — | &self | 0 | 0 | `render_sidebar_filter` | The sidebar: the panel only. |
| 17542–17729 | 188 | — | &self | 5 | 5 | `render_filter_field` | One filter field, as a row `row_height` tall. |
| 17731–17896 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | — |
| 17898–17990 | 93 | — | &mut self | 2 | 3 | `render_right_pane` | The right pane: header, mode body, mode switcher, and the resize band on its left edge. |
| 17992–18013 | 22 | — | &self | 1 | 1 | `render_right_pane_header` | The strip at the top of the pane. |
| 18015–18029 | 15 | — | &mut self | 2 | 2 | `render_right_pane_body` | Turn the selected mode into the content the pane frames. |
| 18031–18035 | 5 | — | &mut self | 1 | 1 | `right_pane_content` | — |
| 18037–18083 | 47 | — | &mut self | 1 | 3 | `right_pane_outline` | The outline of the active note, or the reason there is none. |
| 18085–18102 | 18 | — | &self | 0 | 0 | `centre_outline_row` | Put outline row `active` in the middle of the pane. |
| 18104–18220 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | — |
| 18222–18265 | 44 | — | &mut self | 2 | 1 | `sync_outline_list_rows` | Splice the outline list to the headings currently in the note. |
| 18267–18304 | 38 | — | &mut self | 1 | 1 | `activate_outline_heading` | Jump the editor to a heading. |
| 18306–18326 | 21 | — | &self | 1 | 1 | `render_right_pane_switcher` | The mode switcher at the bottom of the pane. |
| 18328–18356 | 29 | — | &self | 1 | 3 | `right_pane_mode_button` | — |
| 18358–18397 | 40 | — | &self | 2 | 3 | `status_right_pane_toggle` | The topbar toggle, placed to the right of the editor-fullscreen control. |
| 18399–18427 | 29 | — | &self | 2 | 3 | `sidebar_follow_button` | — |
| 18429–18458 | 30 | — | &self | 1 | 3 | `tree_sort_button` | — |
| 18460–18522 | 63 | — | &self | 3 | 5 | `collapse_tree_button` | The sidebar's expand/collapse-all control. |
| 18524–18546 | 23 | — | &self | 0 | 3 | `sidebar_settings_button` | The settings entry point that used to live in the sidebar footer. |
| 18548–18567 | 20 | — | &self | 0 | 1 | `rail_search_button` | The search mode's rail entry. |
| 18569–18590 | 22 | — | &self | 0 | 1 | `rail_open_vault_button` | The file-tree mode's rail entry. |
| 18592–18607 | 16 | — | &self | 0 | 1 | `rail_flat_files_button` | — |
| 18609–18660 | 52 | — | &self | 1 | 4 | `rail_plugin_button` | A plugin command's rail entry. |
| 18662–18708 | 47 | — | &self | 3 | 3 | `rail_plugin_overflow_button` | The rail's overflow control: the arrow that opens the popup holding the plugin modes that |
| 18710–18782 | 73 | — | &self | 4 | 2 | `render_activity_rail_plugin_overflow` | The popup behind the rail's overflow arrow. |
| 18784–18812 | 29 | — | &self | 0 | 3 | `new_note_button` | — |
| 18814–18842 | 29 | — | &self | 0 | 3 | `new_folder_button` | — |
| 18844–18903 | 60 | — | &self | 0 | 3 | `top_vault_selector` | The vault selector, at the left end of the top command bar. |
| 18905–18941 | 37 | — | &self | 2 | 3 | `status_sidebar_toggle` | The sidebar toggle, at the left end of the bottom bar. |
| 18943–19028 | 86 | — | &self | 7 | 4 | `render_search_correction_strip` | — |
| 19030–19066 | 37 | — | &self | 3 | 1 | `render_search_stats_strip` | — |
| 19068–19118 | 51 | — | &mut self | 3 | 2 | `prepare_search_result_rows` | Rebuild the prepared sidebar search rows when any of their inputs changed. |
| 19120–19147 | 28 | — | &mut self | 3 | 1 | `reveal_search_results_page_when_visible` | Reveal the next page of content hits when the last loaded row is already on screen. |
| 19149–19164 | 16 | — | &mut self | 2 | 2 | `sync_search_results_list` | Keep the virtual list's item count in step with the prepared rows. |
| 19166–19183 | 18 | — | &mut self | 2 | 1 | `reveal_selected_search_result` | Scroll the selected row into view. |
| 19185–19204 | 20 | — | &mut self | 2 | 1 | `activate_search_result_row` | Open the prepared sidebar search row the user activated. |
| 19206–19642 | 437 | — | &mut self | 11 | 8 | `render_global_search` | — |
| 19644–19802 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | The breadcrumb row. `Stateful` because the row owns the read-only double click: `.id()` is what |
| 19804–19915 | 112 | — | &mut self | 1 | 3 | `render_topbar` | — |
| 19917–20141 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | The tab strip, which belongs to the editor column. |
| 20143–20171 | 29 | — | &self | 1 | 4 | `render_document_more_control` | — |
| 20173–20177 | 5 | — | &self | 0 | 0 | `editor_focus_mode_active` | — |
| 20179–20204 | 26 | — | &mut self | 1 | 1 | `sync_editor_focus_mode_panels` | Keep the transient panel composition coherent with the editor's fullscreen mode. |
| 20206–20244 | 39 | — | &mut self | 4 | 2 | `toggle_editor_focus_mode` | — |
| 20246–20265 | 20 | — | &self | 0 | 0 | `render_editor_page_controls` | The editor's page navigation: one chevron up, one chevron down. |
| 20267–20315 | 49 | — | &self | 5 | 8 | `page_control` | One half of the page pair. |
| 20317–20340 | 24 | — | &self | 1 | 3 | `render_editor_focus_control` | — |
| 20342–20370 | 29 | — | &self | 2 | 3 | `history_button` | — |
| 20372–20488 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | — |
| 20490–20558 | 69 | — | &mut self | 6 | 6 | `scroll_editor_to_top` | 1 await |
| 20560–20580 | 21 | — | &mut self | 2 | 1 | `finish_scroll_editor_to_top` | — |
| 20582–20611 | 30 | — | &mut self | 1 | 1 | `scroll_editor_to_bottom` | Jump the editor to the very bottom of the document — the `Shift` half of the page-down control. |
| 20613–20781 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | — |
| 20783–20865 | 83 | — | &mut self | 7 | 3 | `render_editor` | — |
| 20867–20881 | 15 | — | &mut self | 1 | 1 | `focus_find_field` | Move input focus to one of the find bar's fields, opening the replace row when the |
| 20883–20889 | 7 | — | &self | 2 | 1 | `find_field_text` | The text of one find field, without moving focus. |
| 20891–20925 | 35 | — | &self | 2 | 2 | `find_input_byte_for_point` | The byte offset in one find field that lies under `point`. |
| 20927–20956 | 30 | — | &mut self | 3 | 5 | `begin_find_field_pointer` | Press inside one find field: focus it, then place the caret, extend the existing selection |
| 20958–20982 | 25 | — | &mut self | 2 | 1 | `update_find_field_drag` | Extend a find-field selection while the left button is held, which is what makes the |
| 20984–21111 | 128 | — | &self | 8 | 2 | `render_find_field` | One of the find bar's two single-line fields. |
| 21113–21584 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | The in-note find bar. |
| 21586–21643 | 58 | — | &mut self | 0 | 1 | `render_conflict_banner` | — |
| 21645–21659 | 15 | — | &self | 1 | 2 | `status_bar_inset` | The bottom inset a floating surface needs so it clears the bottom bar. |
| 21661–21793 | 133 | — | &mut self | 1 | 4 | `render_status` | The bottom bar: the sidebar toggle and the mode rail on the left, the file readouts and the |
| 21795–21839 | 45 | — | &self | 10 | 2 | `render_activity_rail` | The horizontal mode rail that sits at the left end of the bottom bar. |
| 21841–21894 | 54 | — | &self | 3 | 4 | `rail_button` | One control in the horizontal mode rail. |
| 21896–21969 | 74 | — | &self | 1 | 2 | `render_spotlight_row` | A palette row whose title is a file name, a folder name or a command title. |
| 21971–22066 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | — |
| 22068–22076 | 9 | — | &self | 0 | 0 | `render_spotlight_section_header` | — |
| 22078–22560 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | — |
| 22562–22644 | 83 | — | &self | 3 | 2 | `render_vault_switcher_search_field` | The vault switcher's name filter, rendered as the popup's header row. |
| 22646–22832 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | — |
| 22834–22841 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 22843–22861 | 19 | — | &mut self | 4 | 2 | `adjust_font_size` | — |
| 22863–22878 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 22880–22890 | 11 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 22892–22932 | 41 | — | &self | 0 | 2 | `settings_font_button` | — |
| 22934–23074 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | — |
| 23076–23100 | 25 | — | — | 0 | 1 | `settings_button` | — |
| 23102–23130 | 29 | — | &self | 2 | 2 | `settings_nav_item` | — |
| 23132–23164 | 33 | — | — | 0 | 0 | `settings_row` | — |
| 23166–23897 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | — |
| 23899–24040 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | — |
| 24042–24109 | 68 | — | &mut self | 4 | 3 | `render_spell_suggestion_menu` | — |
| 24111–24780 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | — |
| 24782–24928 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | — |
| 24930–24949 | 20 | — | &self | 0 | 1 | `render_notice` | — |

<a id="f15-at-24952"></a>

#### `impl Drop for WorkspaceWindow` — lines 24952–24981 · 30 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24953–24980 | 28 | — | &mut self | 4 | 1 | `drop` | — |

<a id="f15-at-24983"></a>

#### `impl EntityInputHandler for WorkspaceWindow` — lines 24983–25498 · 516 lines · 8 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24984–25034 | 51 | — | &mut self | 5 | 2 | `text_for_range` | — |
| 25036–25101 | 66 | — | &mut self | 6 | 2 | `selected_text_range` | — |
| 25103–25140 | 38 | — | &self | 5 | 2 | `marked_text_range` | — |
| 25142–25165 | 24 | — | &mut self | 4 | 1 | `unmark_text` | — |
| 25167–25238 | 72 | — | &mut self | 11 | 4 | `replace_text_in_range` | — |
| 25240–25334 | 95 | — | &mut self | 12 | 3 | `replace_and_mark_text_in_range` | — |
| 25336–25432 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | — |
| 25434–25497 | 64 | — | &mut self | 5 | 3 | `character_index_for_point` | — |

<a id="f15-at-25500"></a>

#### `impl Focusable for WorkspaceWindow` — lines 25500–25504 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 25501–25503 | 3 | — | &self | 0 | 0 | `focus_handle` | — |

<a id="f15-at-25512"></a>

#### `impl Render for EditorSurface` — lines 25512–26277 · 766 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 25513–26276 | 764 | — | &mut self | 31 | 7 | `render` | — |

<a id="f15-at-26279"></a>

#### `impl Render for WorkspaceWindow` — lines 26279–26518 · 240 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 26280–26517 | 238 | — | &mut self | 5 | 3 | `render` | — |

<a id="f15-traits"></a>

### Traits

_No trait definitions._

<a id="f15-fns"></a>

### Free functions

1 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 894–908 | 15 | — | 0 | 1 | `plugin_manifest_color` | — |

<a id="f15-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 655–667 | 13 | — | struct | `FlatPreviewEntry` | 2 | — | One file's cached text preview for the two-line flat list. |
| 675–680 | 6 | — | enum | `RenameSurface` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 682–693 | 12 | — | struct | `RenameEdit` | 8 | Clone, Debug | — |
| 695–700 | 6 | — | struct | `ExpectedSelfRename` | 3 | Clone, Debug | — |
| 702–721 | 20 | — | struct | `PendingRenamePreview` | 4 | Clone, Debug | The name a rename keeps showing while its filesystem operation is in flight. |
| 723–734 | 12 | — | struct | `PendingGitRenameDecision` | 9 | Clone, Debug | — |
| 736–742 | 7 | — | struct | `GitRenameInFlight` | 4 | Clone, Debug | — |
| 744–753 | 10 | — | enum | `ContextMenuTarget` | 5 | Clone, Debug | — |
| 755–761 | 7 | — | struct | `ContextMenuState` | 3 | Clone, Debug | — |
| 763–778 | 16 | — | struct | `ContextMenuSpelling` | 2 | Clone, Debug | A spelling request raised by the editor's right-click menu rather than by `Alt+Enter`. |
| 796–800 | 5 | — | struct | `PendingSpellSuggestion` | 2 | Clone, Debug | — |
| 802–811 | 10 | — | struct | `SpellSuggestionMenu` | 7 | Clone, Debug | — |
| 813–817 | 5 | — | enum | `NavigationDisposition` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 819–829 | 11 | — | enum | `SettingsSection` | 8 | Clone, Copy, Debug, PartialEq, Eq | — |
| 872–878 | 7 | — | enum | `FontSettingTarget` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 910–918 | 9 | — | enum | `ScrollbarKind` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 920–924 | 5 | — | struct | `ScrollbarDrag` | 2 | Clone, Copy, Debug | — |
| 926–933 | 8 | — | struct | `MinimapPointerGesture` | 3 | Clone, Copy, Debug | — |
| 935–939 | 5 | — | enum | `SidebarFileView` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 941–946 | 6 | — | enum | `SidebarPanelMode` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 948–954 | 7 | — | struct | `TreeDragState` | 4 | Clone, Copy, Debug | — |
| 956–960 | 5 | — | enum | `ActivityRailSection` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 962–966 | 5 | — | struct | `ActivityRailItem` | 2 | Clone, Debug, PartialEq, Eq | — |
| 968–973 | 6 | — | struct | `ActivityRailDragState` | 3 | Clone, Debug | — |
| 984–1002 | 19 | — | enum | `FileOperationKind` | 4 | Clone, Debug | — |
| 1024–1028 | 5 | — | struct | `PendingFileOperation` | 2 | Clone, Debug | — |
| 1030–1034 | 5 | — | struct | `PendingVaultSwitch` | 3 | — | — |
| 1036–1040 | 5 | — | struct | `ExternalClosePrompt` | 2 | Clone, Debug | — |
| 1042–1047 | 6 | — | struct | `EditorShapedLineLayout` | 3 | Clone | — |
| 1049–1053 | 5 | — | enum | `EditorTextLayout` | 2 | Clone | — |
| 1294–1305 | 12 | — | struct | `EditorBlockLayout` | 5 | Clone | — |
| 1316–1331 | 16 | — | struct | `EditorPointerRowLayout` | 6 | Clone | — |
| 1333–1340 | 8 | — | struct | `EditorPointerCellLayout` | 3 | Clone | One cell of a rendered Markdown table row, as the pointer needs it: where the cell was pa… |
| 1342–1353 | 12 | — | struct | `EditorDragAutoscroll` | 3 | Clone, Copy, Debug | The edge-autoscroll that keeps a drag-selection growing while the pointer is held at (or… |
| 1355–1367 | 13 | — | struct | `PendingEditorBlockLayout` | 3 | Clone | — |
| 1381–1387 | 7 | — | struct | `PendingTransformPreview` | 2 | Clone, Debug | — |
| 1389–1393 | 5 | — | struct | `PluginCommandChoice` | 2 | Clone, Debug | — |
| 1395–1405 | 11 | — | struct | `PluginCommandPicker` | 4 | Clone, Debug | — |
| 1407–1413 | 7 | — | struct | `EditorFontMetricsCache` | 4 | Clone, Debug | — |
| 1415–1422 | 8 | — | struct | `EditorPreparedBlockKey` | 5 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1424–1427 | 4 | — | struct | `EditorPreparedBlockCacheEntry` | 2 | — | — |
| 1429–1434 | 6 | — | struct | `EditorPreparedBlockCache` | 3 | Default | — |
| 1436–1440 | 5 | — | struct | `EditorShapedLineKey` | 2 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1442–1445 | 4 | — | struct | `EditorShapedLineCacheEntry` | 2 | — | — |
| 1447–1452 | 6 | — | struct | `EditorShapedLineCache` | 3 | Default | — |
| 1454–1459 | 6 | — | struct | `EditorNumberShapeKey` | 3 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1461–1464 | 4 | — | struct | `EditorNumberShapeCacheEntry` | 2 | — | — |
| 1466–1471 | 6 | — | struct | `EditorNumberShapeCache` | 3 | Default | — |
| 1473–1478 | 6 | — | struct | `EditorTableMetrics` | 2 | — | Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* wid… |
| 1480–1484 | 5 | — | struct | `EditorTableMetricsEntry` | 3 | — | — |
| 1486–1496 | 11 | — | struct | `EditorTableMetricsCache` | 1 | Default | Caches [`EditorTableMetrics`] per table and per typography. |
| 1742–1749 | 8 | — | struct | `EditorTypographySignature` | 5 | Clone, Debug, PartialEq, Eq | — |
| 1751–1763 | 13 | — | struct | `EditorSurface` | 11 | — | — |
| 1859–1866 | 8 | — | struct | `TreeProjectionCache` | 6 | — | — |
| 1868–1870 | 3 | — | struct | `ControlTooltip` | 1 | — | — |
| 1888–1892 | 5 | — | enum | `FileTooltipPlacement` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 1894–1902 | 9 | — | struct | `FileTooltipOverlay` | 6 | — | — |
| 1904–1913 | 10 | — | struct | `FileTooltipPreview` | 2 | Clone | The wrapped excerpt a file tooltip can carry, with the matched ranges inside `text`. |
| 1915–1917 | 3 | — | struct | `TtsRenderQueueTooltip` | 1 | — | — |
| 1943–1948 | 6 | — | struct | `QueuedTtsRender` | 3 | Clone, Debug | — |
| 1950–1954 | 5 | — | struct | `PendingTtsConsent` | 2 | Clone | — |
| 1956–1963 | 8 | — | enum | `PendingTtsAction` | 2 | Clone | — |
| 1965–1971 | 7 | — | struct | `PendingReadAloudDocumentChange` | 4 | Clone, Copy, Debug | — |
| 1973–2007 | 35 | — | struct | `EditorScrollRequest` | 5 | Clone, Copy, Debug | A queued editor scroll: which source line to bring into view, and where in the viewport it |
| 2009–2026 | 18 | — | enum | `EditorPageTurn` | 3 | Clone, Copy, Debug, Default, PartialEq, Eq | Where a page turn is in its life. |
| 2028–2039 | 12 | — | struct | `CodeCopyConfirmation` | 3 | Clone, Copy, Debug, PartialEq, Eq | A code block whose copy control is showing its confirmation. |
| 2051–2066 | 16 | — | struct | `ReplaceUndoReveal` | 3 | Clone, Copy, Debug | Where a single find-bar replacement wrote, and the revision it produced. |
| 2068–2460 | 393 | pub | struct | `WorkspaceWindow` | 187 | — | — |
| 2462–2471 | 10 | — | enum | `LinkDestination` | 2 | — | What a link under the caret resolves to, decided while the document is still borrowed. |
| 26532–26537 | 6 | — | enum | `RenameWordClass` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 26548–26560 | 13 | — | struct | `EditorScrollbarFrameUnits` | 4 | Clone, Copy, Debug | One frame of editor scrollbar and minimap-viewport geometry, resolved from a single autho… |
| 26562–26584 | 23 | — | enum | `EditorPositionAuthority` | 2 | Clone, Copy, Debug, PartialEq, Eq | Which source names the viewport's **top** this frame. |

<a id="f15-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `FlatPreviewEntry` struct | field | `modified` | `Option<SystemTime>` | 663 | — | — |
| `FlatPreviewEntry` struct | field | `preview` | `Option<SharedString>` | 664 | — | The single-line preview, or `None` when the file could not be read at all. A failure is c… |
| `RenameSurface` enum | variant | `Tree` | — | 677 | — | — |
| `RenameSurface` enum | variant | `Flat` | — | 678 | — | — |
| `RenameSurface` enum | variant | `Header` | — | 679 | — | — |
| `RenameEdit` struct | field | `file_id` | `FileId` | 684 | — | — |
| `RenameEdit` struct | field | `relative_path` | `inkvault_core::VaultRelativePath` | 685 | — | — |
| `RenameEdit` struct | field | `original_value` | `String` | 686 | — | — |
| `RenameEdit` struct | field | `value` | `String` | 687 | — | — |
| `RenameEdit` struct | field | `cursor` | `usize` | 688 | — | — |
| `RenameEdit` struct | field | `selection_anchor` | `Option<usize>` | 689 | — | — |
| `RenameEdit` struct | field | `surface` | `RenameSurface` | 690 | — | — |
| `RenameEdit` struct | field | `focus_editor_after_commit` | `bool` | 691 | — | Header-only Tab intent: commit the normalized rename, then place the caret at source star… |
| `ExpectedSelfRename` struct | field | `from` | `VaultRelativePath` | 697 | — | — |
| `ExpectedSelfRename` struct | field | `to` | `VaultRelativePath` | 698 | — | — |
| `ExpectedSelfRename` struct | field | `allow_reverse` | `bool` | 699 | — | — |
| `PendingRenamePreview` struct | field | `file_id` | `FileId` | 714 | — | — |
| `PendingRenamePreview` struct | field | `to` | `VaultRelativePath` | 715 | — | The destination path; the preview retires once the tree carries this. |
| `PendingRenamePreview` struct | field | `label` | `String` | 717 | — | The sidebar label. A file keeps its extension, a folder is the new name verbatim. |
| `PendingRenamePreview` struct | field | `stem` | `String` | 719 | — | The stem the editor's virtual title draws. |
| `PendingGitRenameDecision` struct | field | `generation` | `u64` | 725 | — | — |
| `PendingGitRenameDecision` struct | field | `file_id` | `FileId` | 726 | — | — |
| `PendingGitRenameDecision` struct | field | `surface` | `RenameSurface` | 727 | — | — |
| `PendingGitRenameDecision` struct | field | `original_value` | `String` | 728 | — | — |
| `PendingGitRenameDecision` struct | field | `from` | `VaultRelativePath` | 729 | — | — |
| `PendingGitRenameDecision` struct | field | `to` | `VaultRelativePath` | 730 | — | — |
| `PendingGitRenameDecision` struct | field | `new_stem` | `String` | 731 | — | — |
| `PendingGitRenameDecision` struct | field | `checking` | `bool` | 732 | — | — |
| `PendingGitRenameDecision` struct | field | `focus_editor_after_commit` | `bool` | 733 | — | — |
| `GitRenameInFlight` struct | field | `generation` | `u64` | 738 | — | — |
| `GitRenameInFlight` struct | field | `from` | `VaultRelativePath` | 739 | — | — |
| `GitRenameInFlight` struct | field | `to` | `VaultRelativePath` | 740 | — | — |
| `GitRenameInFlight` struct | field | `baseline` | `VaultTreeSnapshot` | 741 | — | — |
| `ContextMenuTarget` enum | variant | `Editor` | — | 746 | — | — |
| `ContextMenuTarget` enum | variant | `Tree` | `(FileId, SidebarFileView)` | 747 | — | — |
| `ContextMenuTarget` enum | variant | `SidebarSort` | `(SidebarFileView)` | 748 | — | — |
| `ContextMenuTarget` enum | variant | `Document` | — | 749 | — | — |
| `ContextMenuTarget` enum | variant | `Tab` | `(TabId)` | 750 | — | The tab strip. The id is the tab the gesture started on, which is *not* necessarily the |
| `ContextMenuState` struct | field | `position` | `Point<Pixels>` | 757 | — | — |
| `ContextMenuState` struct | field | `target` | `ContextMenuTarget` | 758 | — | — |
| `ContextMenuState` struct | field | `spelling` | `Option<ContextMenuSpelling>` | 759 | — | Set when the editor menu was opened over a misspelled word. |
| `ContextMenuSpelling` struct | field | `request` | `SpellSuggestionRequest` | 771 | — | — |
| `ContextMenuSpelling` struct | field | `suggestions` | `Arc<[String]>` | 772 | — | The corrections known for the word before the menu was built. |
| `PendingSpellSuggestion` struct | field | `request` | `SpellSuggestionRequest` | 798 | — | — |
| `PendingSpellSuggestion` struct | field | `anchor` | `Point<Pixels>` | 799 | — | — |
| `SpellSuggestionMenu` struct | field | `document_id` | `DocumentId` | 804 | — | — |
| `SpellSuggestionMenu` struct | field | `revision` | `Revision` | 805 | — | — |
| `SpellSuggestionMenu` struct | field | `source_range` | `Range<SourceOffset>` | 806 | — | — |
| `SpellSuggestionMenu` struct | field | `word` | `String` | 807 | — | — |
| `SpellSuggestionMenu` struct | field | `suggestions` | `Arc<[String]>` | 808 | — | — |
| `SpellSuggestionMenu` struct | field | `selected_index` | `usize` | 809 | — | — |
| `SpellSuggestionMenu` struct | field | `anchor` | `Point<Pixels>` | 810 | — | — |
| `NavigationDisposition` enum | variant | `CurrentTab` | — | 815 | — | — |
| `NavigationDisposition` enum | variant | `NewTab` | — | 816 | — | — |
| `SettingsSection` enum | variant | `General` | — | 821 | — | — |
| `SettingsSection` enum | variant | `Appearance` | — | 822 | — | — |
| `SettingsSection` enum | variant | `Interface` | — | 823 | — | — |
| `SettingsSection` enum | variant | `Editor` | — | 824 | — | — |
| `SettingsSection` enum | variant | `FilesAndLinks` | — | 825 | — | — |
| `SettingsSection` enum | variant | `Hotkeys` | — | 826 | — | — |
| `SettingsSection` enum | variant | `CorePlugins` | — | 827 | — | — |
| `SettingsSection` enum | variant | `CommunityPlugins` | — | 828 | — | — |
| `FontSettingTarget` enum | variant | `Interface` | — | 874 | — | — |
| `FontSettingTarget` enum | variant | `Tree` | — | 875 | — | — |
| `FontSettingTarget` enum | variant | `Editor` | — | 876 | — | — |
| `FontSettingTarget` enum | variant | `Code` | — | 877 | — | — |
| `ScrollbarKind` enum | variant | `Tree` | — | 912 | — | — |
| `ScrollbarKind` enum | variant | `Editor` | — | 913 | — | — |
| `ScrollbarKind` enum | variant | `GitHistory` | — | 914 | — | — |
| `ScrollbarKind` enum | variant | `RightPane` | — | 915 | — | The right pane's outline list. A separate kind rather than a reuse of `Tree` because the… |
| `ScrollbarDrag` struct | field | `kind` | `ScrollbarKind` | 922 | — | — |
| `ScrollbarDrag` struct | field | `pointer_delta` | `f32` | 923 | — | — |
| `MinimapPointerGesture` struct | field | `press_y` | `f32` | 928 | — | — |
| `MinimapPointerGesture` struct | field | `grab_offset_fraction` | `f32` | 929 | — | Where in the band the reader took hold, as a panel fraction. The drag keeps that point un… |
| `MinimapPointerGesture` struct | field | `dragging` | `bool` | 932 | — | — |
| `SidebarFileView` enum | variant | `Tree` | — | 937 | — | — |
| `SidebarFileView` enum | variant | `Flat` | — | 938 | — | — |
| `SidebarPanelMode` enum | variant | `Tree` | — | 943 | — | — |
| `SidebarPanelMode` enum | variant | `FlatFiles` | — | 944 | — | — |
| `SidebarPanelMode` enum | variant | `GitChanges` | — | 945 | — | — |
| `TreeDragState` struct | field | `file_id` | `FileId` | 950 | — | — |
| `TreeDragState` struct | field | `origin` | `Point<Pixels>` | 951 | — | — |
| `TreeDragState` struct | field | `dragging` | `bool` | 952 | — | — |
| `TreeDragState` struct | field | `view` | `SidebarFileView` | 953 | — | — |
| `ActivityRailSection` enum | variant | `System` | — | 958 | — | — |
| `ActivityRailSection` enum | variant | `Community` | — | 959 | — | — |
| `ActivityRailItem` struct | field | `section` | `ActivityRailSection` | 964 | — | — |
| `ActivityRailItem` struct | field | `key` | `String` | 965 | — | — |
| `ActivityRailDragState` struct | field | `item` | `ActivityRailItem` | 970 | — | — |
| `ActivityRailDragState` struct | field | `origin` | `Point<Pixels>` | 971 | — | — |
| `ActivityRailDragState` struct | field | `dragging` | `bool` | 972 | — | — |
| `FileOperationKind` enum | variant | `Rename` | `{ from: VaultRelativePath, new_stem: String }` | 986 | — | — |
| `FileOperationKind` enum | variant | `GitRename` | `{ from: VaultRelativePath, to: VaultRelativePath }` | 990 | — | — |
| `FileOperationKind` enum | variant | `Move` | `{ from: VaultRelativePath, destination: Option<VaultRelativePath> }` | 994 | — | — |
| `FileOperationKind` enum | variant | `Trash` | `{ from: VaultRelativePath, affected_files: Vec<FileId> }` | 998 | — | — |
| `PendingFileOperation` struct | field | `kind` | `FileOperationKind` | 1026 | — | — |
| `PendingFileOperation` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1027 | — | — |
| `PendingVaultSwitch` struct | field | `path` | `std::path::PathBuf` | 1031 | — | — |
| `PendingVaultSwitch` struct | field | `window` | `AnyWindowHandle` | 1032 | — | — |
| `PendingVaultSwitch` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1033 | — | — |
| `ExternalClosePrompt` struct | field | `relative_path` | `VaultRelativePath` | 1038 | — | — |
| `ExternalClosePrompt` struct | field | `waiting` | `bool` | 1039 | — | — |
| `EditorShapedLineLayout` struct | field | `line` | `Arc<ShapedLine>` | 1044 | — | — |
| `EditorShapedLineLayout` struct | field | `bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 1045 | — | — |
| `EditorShapedLineLayout` struct | field | `line_height` | `Pixels` | 1046 | — | — |
| `EditorTextLayout` enum | variant | `Rich` | `(TextLayout)` | 1051 | — | — |
| `EditorTextLayout` enum | variant | `Shaped` | `(EditorShapedLineLayout)` | 1052 | — | — |
| `EditorBlockLayout` struct | field | `map` | `Arc<DisplayMap>` | 1296 | — | Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its |
| `EditorBlockLayout` struct | field | `block_index` | `usize` | 1299 | — | — |
| `EditorBlockLayout` struct | field | `line_index` | `usize` | 1300 | — | — |
| `EditorBlockLayout` struct | field | `layout` | `EditorTextLayout` | 1301 | — | — |
| `EditorBlockLayout` struct | field | `visible_offset` | `usize` | 1302 | — | Byte offset in the block's visible text where this shaped layout begins. Hanging-list |
| `EditorPointerRowLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1318 | — | — |
| `EditorPointerRowLayout` struct | field | `block_index` | `usize` | 1319 | — | — |
| `EditorPointerRowLayout` struct | field | `line_index` | `usize` | 1320 | — | — |
| `EditorPointerRowLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1321 | — | — |
| `EditorPointerRowLayout` struct | field | `visible_offset` | `usize` | 1322 | — | — |
| `EditorPointerRowLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1323 | — | One entry per cell of a rendered Markdown table row, in column order; empty otherwise. |
| `EditorPointerCellLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1337 | — | — |
| `EditorPointerCellLayout` struct | field | `layout` | `EditorTextLayout` | 1338 | — | — |
| `EditorPointerCellLayout` struct | field | `visible_offset` | `usize` | 1339 | — | — |
| `EditorDragAutoscroll` struct | field | `velocity` | `f32` | 1346 | — | Signed pixels per tick; positive scrolls the document forward (the viewport moves down). |
| `EditorDragAutoscroll` struct | field | `pointer` | `Point<Pixels>` | 1348 | — | The pointer position the selection keeps being extended to. The pointer does not have to… |
| `EditorDragAutoscroll` struct | field | `generation` | `u64` | 1351 | — | Identifies the owning gesture; a newer gesture retires an older task. |
| `PendingEditorBlockLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1357 | — | The row's own text layout, when the row is one run of text. `None` for a rendered Markdown |
| `PendingEditorBlockLayout` struct | field | `visible_offset` | `usize` | 1360 | — | — |
| `PendingEditorBlockLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1361 | — | One entry per cell of a rendered Markdown table row; empty for every other row. |
| `PendingTransformPreview` struct | field | `plan` | `TransformPlan` | 1383 | — | — |
| `PendingTransformPreview` struct | field | `rows` | `Arc<[crate::plugins::transform::TransformPreviewRow]>` | 1384 | — | Aligned side-by-side rows. One row is one *change*, so a deleted line carries a `None` af… |
| `PluginCommandChoice` struct | field | `id` | `String` | 1391 | — | — |
| `PluginCommandChoice` struct | field | `title` | `String` | 1392 | — | — |
| `PluginCommandPicker` struct | field | `plugin_id` | `String` | 1397 | — | — |
| `PluginCommandPicker` struct | field | `plugin_name` | `String` | 1398 | — | — |
| `PluginCommandPicker` struct | field | `target_file_name` | `Option<String>` | 1399 | — | Full file name of the document the chosen command will transform. |
| `PluginCommandPicker` struct | field | `commands` | `Vec<PluginCommandChoice>` | 1404 | — | — |
| `EditorFontMetricsCache` struct | field | `family` | `String` | 1409 | — | — |
| `EditorFontMetricsCache` struct | field | `pixel_size` | `f32` | 1410 | — | — |
| `EditorFontMetricsCache` struct | field | `ch_advance` | `f32` | 1411 | — | — |
| `EditorFontMetricsCache` struct | field | `space_advance` | `f32` | 1412 | — | — |
| `EditorPreparedBlockKey` struct | field | `document_id` | `DocumentId` | 1417 | — | — |
| `EditorPreparedBlockKey` struct | field | `revision` | `Revision` | 1418 | — | — |
| `EditorPreparedBlockKey` struct | field | `projection_generation` | `u64` | 1419 | — | — |
| `EditorPreparedBlockKey` struct | field | `block_index` | `usize` | 1420 | — | — |
| `EditorPreparedBlockKey` struct | field | `theme_generation` | `u64` | 1421 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `prepared` | `Arc<editor_block::PreparedBlock>` | 1425 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `stamp` | `u64` | 1426 | — | — |
| `EditorPreparedBlockCache` struct | field | `entries` | `HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>` | 1431 | — | — |
| `EditorPreparedBlockCache` struct | field | `lru` | `VecDeque<(EditorPreparedBlockKey, u64)>` | 1432 | — | — |
| `EditorPreparedBlockCache` struct | field | `clock` | `u64` | 1433 | — | — |
| `EditorShapedLineKey` struct | field | `prepared` | `EditorPreparedBlockKey` | 1438 | — | — |
| `EditorShapedLineKey` struct | field | `typography_generation` | `u64` | 1439 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1443 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `stamp` | `u64` | 1444 | — | — |
| `EditorShapedLineCache` struct | field | `entries` | `HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>` | 1449 | — | — |
| `EditorShapedLineCache` struct | field | `lru` | `VecDeque<(EditorShapedLineKey, u64)>` | 1450 | — | — |
| `EditorShapedLineCache` struct | field | `clock` | `u64` | 1451 | — | — |
| `EditorNumberShapeKey` struct | field | `value` | `usize` | 1456 | — | — |
| `EditorNumberShapeKey` struct | field | `typography_generation` | `u64` | 1457 | — | — |
| `EditorNumberShapeKey` struct | field | `theme_generation` | `u64` | 1458 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1462 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `stamp` | `u64` | 1463 | — | — |
| `EditorNumberShapeCache` struct | field | `entries` | `HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>` | 1468 | — | — |
| `EditorNumberShapeCache` struct | field | `lru` | `VecDeque<(EditorNumberShapeKey, u64)>` | 1469 | — | — |
| `EditorNumberShapeCache` struct | field | `clock` | `u64` | 1470 | — | — |
| `EditorTableMetrics` struct | field | `min` | `Vec<f32>` | 1476 | — | — |
| `EditorTableMetrics` struct | field | `max` | `Vec<f32>` | 1477 | — | — |
| `EditorTableMetricsEntry` struct | field | `columns` | `Arc<MarkdownTableColumns>` | 1481 | — | — |
| `EditorTableMetricsEntry` struct | field | `typography_generation` | `u64` | 1482 | — | — |
| `EditorTableMetricsEntry` struct | field | `metrics` | `Arc<EditorTableMetrics>` | 1483 | — | — |
| `EditorTableMetricsCache` struct | field | `entries` | `Vec<EditorTableMetricsEntry>` | 1495 | — | — |
| `EditorTypographySignature` struct | field | `editor_font_family` | `String` | 1744 | — | — |
| `EditorTypographySignature` struct | field | `code_font_family` | `String` | 1745 | — | — |
| `EditorTypographySignature` struct | field | `font_size_bits` | `u32` | 1746 | — | — |
| `EditorTypographySignature` struct | field | `ui_zoom_bits` | `u32` | 1747 | — | — |
| `EditorTypographySignature` struct | field | `reading_mode` | `bool` | 1748 | — | — |
| `EditorSurface` struct | field | `workspace` | `WeakEntity<WorkspaceWindow>` | 1752 | — | — |
| `EditorSurface` struct | field | `font_metrics_cache` | `Option<EditorFontMetricsCache>` | 1753 | — | — |
| `EditorSurface` struct | field | `prepared_blocks` | `Rc<RefCell<EditorPreparedBlockCache>>` | 1754 | — | — |
| `EditorSurface` struct | field | `shaped_lines` | `Rc<RefCell<EditorShapedLineCache>>` | 1755 | — | — |
| `EditorSurface` struct | field | `number_lines` | `Rc<RefCell<EditorNumberShapeCache>>` | 1756 | — | — |
| `EditorSurface` struct | field | `table_metrics` | `Rc<RefCell<EditorTableMetricsCache>>` | 1757 | — | — |
| `EditorSurface` struct | field | `viewport_scene` | `crate::ui::editor_viewport_paint::ViewportScene` | 1758 | — | — |
| `EditorSurface` struct | field | `last_projection` | `Option<Arc<DisplayMap>>` | 1759 | — | — |
| `EditorSurface` struct | field | `projection_generation` | `u64` | 1760 | — | — |
| `EditorSurface` struct | field | `typography_signature` | `Option<EditorTypographySignature>` | 1761 | — | — |
| `EditorSurface` struct | field | `typography_generation` | `u64` | 1762 | — | — |
| `TreeProjectionCache` struct | field | `tree_version` | `u64` | 1860 | — | — |
| `TreeProjectionCache` struct | field | `tree_nodes` | `Arc<[inkvault_core::vault::VaultNode]>` | 1861 | — | — |
| `TreeProjectionCache` struct | field | `sort_mode` | `TreeSortMode` | 1862 | — | — |
| `TreeProjectionCache` struct | field | `expanded_epoch` | `u64` | 1863 | — | — |
| `TreeProjectionCache` struct | field | `manual_epoch` | `u64` | 1864 | — | — |
| `TreeProjectionCache` struct | field | `rows` | `Arc<[VisibleTreeRow]>` | 1865 | — | — |
| `ControlTooltip` struct | field | `text` | `SharedString` | 1869 | — | — |
| `FileTooltipPlacement` enum | variant | `Sidebar` | — | 1890 | — | — |
| `FileTooltipPlacement` enum | variant | `Breadcrumb` | — | 1891 | — | — |
| `FileTooltipOverlay` struct | field | `key` | `String` | 1895 | — | — |
| `FileTooltipOverlay` struct | field | `headline` | `SharedString` | 1896 | — | — |
| `FileTooltipOverlay` struct | field | `details` | `Vec<SharedString>` | 1897 | — | — |
| `FileTooltipOverlay` struct | field | `preview` | `Option<FileTooltipPreview>` | 1898 | — | Optional wrapped, match-highlighted excerpt of the note, shown under the details. |
| `FileTooltipOverlay` struct | field | `anchor` | `Point<Pixels>` | 1900 | — | — |
| `FileTooltipOverlay` struct | field | `placement` | `FileTooltipPlacement` | 1901 | — | — |
| `FileTooltipPreview` struct | field | `text` | `SharedString` | 1911 | — | — |
| `FileTooltipPreview` struct | field | `highlights` | `Vec<Range<usize>>` | 1912 | — | — |
| `TtsRenderQueueTooltip` struct | field | `lines` | `Vec<SharedString>` | 1916 | — | — |
| `QueuedTtsRender` struct | field | `file_name` | `String` | 1945 | — | — |
| `QueuedTtsRender` struct | field | `total` | `usize` | 1946 | — | — |
| `QueuedTtsRender` struct | field | `request` | `RecordingRequest` | 1947 | — | — |
| `PendingTtsConsent` struct | field | `backend` | `PluginTtsBackend` | 1952 | — | — |
| `PendingTtsConsent` struct | field | `action` | `PendingTtsAction` | 1953 | — | — |
| `PendingTtsAction` enum | variant | `Playback` | `(inkvault_core::speech::SpeechPlan)` | 1958 | — | — |
| `PendingTtsAction` enum | variant | `Recording` | `{ plan: inkvault_core::speech::SpeechPlan, file_name: String }` | 1959 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `document_id` | `DocumentId` | 1967 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `observed_revision` | `Revision` | 1968 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_source` | `SourceOffset` | 1969 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_after_keep` | `bool` | 1970 | — | — |
| `EditorScrollRequest` struct | field | `source_line` | `usize` | 1981 | — | — |
| `EditorScrollRequest` struct | field | `centred` | `bool` | 1982 | — | Land the line in the middle of the viewport instead of against its top edge. A find hit r… |
| `EditorScrollRequest` struct | field | `centre_offset` | `Option<usize>` | 1986 | — | The source byte whose **visual row** has to end up centred, for a centred request that is… |
| `EditorScrollRequest` struct | field | `landing` | `Option<ListOffset>` | 1991 | — | Land *exactly* here on the final frame, instead of on the line the interpolation ends at. |
| `EditorScrollRequest` struct | field | `path` | `Option<EditorPagePath>` | 1998 | — | The straight pixel line a page turn travels, when the turn has one to travel. |
| `EditorPageTurn` enum | variant | `Idle` | — | 2019 | — | No page turn in flight. |
| `EditorPageTurn` enum | variant | `Travelling` | — | 2022 | — | The tween is running. |
| `EditorPageTurn` enum | variant | `Landed` | — | 2024 | — | The tween has landed and the history has not been settled against the real position yet. |
| `CodeCopyConfirmation` struct | field | `document_id` | `DocumentId` | 2036 | — | — |
| `CodeCopyConfirmation` struct | field | `block_index` | `usize` | 2037 | — | — |
| `CodeCopyConfirmation` struct | field | `token` | `u64` | 2038 | — | — |
| `ReplaceUndoReveal` struct | field | `document_id` | `DocumentId` | 2063 | — | — |
| `ReplaceUndoReveal` struct | field | `revision` | `Revision` | 2064 | — | — |
| `ReplaceUndoReveal` struct | field | `offset` | `SourceOffset` | 2065 | — | — |
| `WorkspaceWindow` struct | field | `app` | `AppModel` | 2069 | — | — |
| `WorkspaceWindow` struct | field | `vault` | `VaultModel` | 2070 | — | — |
| `WorkspaceWindow` struct | field | `vault_metadata` | `VaultMetadata` | 2071 | — | — |
| `WorkspaceWindow` struct | field | `editor` | `EditorViewState` | 2072 | — | — |
| `WorkspaceWindow` struct | field | `search` | `SearchState` | 2073 | — | — |
| `WorkspaceWindow` struct | field | `find` | `FindState` | 2074 | — | — |
| `WorkspaceWindow` struct | field | `find_worker` | `FindWorker` | 2075 | — | — |
| `WorkspaceWindow` struct | field | `events_tx` | `Sender<AppEvent>` | 2076 | — | — |
| `WorkspaceWindow` struct | field | `events_rx` | `Receiver<AppEvent>` | 2077 | — | — |
| `WorkspaceWindow` struct | field | `index_writer` | `IndexWriter` | 2078 | — | — |
| `WorkspaceWindow` struct | field | `search_worker` | `SearchWorker` | 2079 | — | — |
| `WorkspaceWindow` struct | field | `search_highlight_worker` | `SearchHighlightWorker` | 2080 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_worker` | `SpellcheckWorker` | 2081 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_requested` | `Option<(DocumentId, Revision)>` | 2082 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_document` | `Option<DocumentId>` | 2083 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_revision` | `Option<Revision>` | 2084 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_ranges` | `Arc<[Range<SourceOffset>]>` | 2085 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_suggestions` | `HashMap<String, Arc<[String]>>` | 2086 | — | The corrections for the words the last completed spell-check pass flagged, keyed by the w… |
| `WorkspaceWindow` struct | field | `spellcheck_last_error` | `Option<String>` | 2101 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_pending` | `Option<PendingSpellSuggestion>` | 2102 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_menu` | `Option<SpellSuggestionMenu>` | 2103 | — | — |
| `WorkspaceWindow` struct | field | `save_worker` | `SaveWorker` | 2104 | — | — |
| `WorkspaceWindow` struct | field | `git_worker` | `GitWorker` | 2105 | — | — |
| `WorkspaceWindow` struct | field | `git` | `GitUiState` | 2106 | — | — |
| `WorkspaceWindow` struct | field | `minimap_worker` | `MinimapWorker` | 2107 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_worker` | `InlineImageWorker` | 2108 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_cache` | `Rc<RefCell<InlineImageCache>>` | 2109 | — | — |
| `WorkspaceWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 2110 | — | — |
| `WorkspaceWindow` struct | field | `plugin_worker` | `PluginWorker` | 2111 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud` | `ReadAloudState` | 2112 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_worker` | `ReadAloudWorker` | 2113 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recorder` | `ReadAloudRecorder` | 2114 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording` | `RecordingState` | 2115 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording_name` | `Option<String>` | 2116 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_render_queue` | `VecDeque<QueuedTtsRender>` | 2117 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_backend` | `SpeechBackend` | 2118 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_panel_open` | `bool` | 2119 | — | Central floating Read Aloud launch/control palette opened from the activity rail. |
| `WorkspaceWindow` struct | field | `read_aloud_panel_was_open` | `bool` | 2121 | — | Remembered Read Aloud palette visibility across an editor-fullscreen period. Focus mode is |
| `WorkspaceWindow` struct | field | `read_aloud_follow_caret` | `Option<SourceOffset>` | 2126 | — | The caret offset Read Aloud follow last placed, while it owns the caret. The pump compares |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_started_at` | `Option<Instant>` | 2129 | — | When the currently audible chunk started, and which chunk it was. Together with the chunk… |
| `WorkspaceWindow` struct | field | `read_aloud_started_index` | `Option<usize>` | 2138 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_elapsed` | `Duration` | 2139 | — | Audible time already accumulated inside the current chunk, i.e. the position the audio wi… |
| `WorkspaceWindow` struct | field | `read_aloud_pause_started_at` | `Option<Instant>` | 2142 | — | `Some` exactly while the session is paused, so the running anchor is known to be stopped. |
| `WorkspaceWindow` struct | field | `read_aloud_offset` | `Option<(DocumentId, Revision, SourceOffset)>` | 2144 | — | Cached estimate of the source offset Read Aloud is speaking right now, with the document… |
| `WorkspaceWindow` struct | field | `read_aloud_settings_open` | `bool` | 2152 | — | Detailed provider/chunk/buffer settings shown in the ordinary left sidebar. |
| `WorkspaceWindow` struct | field | `sidebar_panel_mode` | `SidebarPanelMode` | 2154 | — | — |
| `WorkspaceWindow` struct | field | `pending_tts_consent` | `Option<PendingTtsConsent>` | 2155 | — | — |
| `WorkspaceWindow` struct | field | `pending_read_aloud_document_change` | `Option<PendingReadAloudDocumentChange>` | 2156 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_accepted_stale_revision` | `Option<(DocumentId, Revision)>` | 2157 | — | — |
| `WorkspaceWindow` struct | field | `plugin_request_generation` | `u64` | 2158 | — | — |
| `WorkspaceWindow` struct | field | `plugin_in_flight` | `Option<u64>` | 2159 | — | — |
| `WorkspaceWindow` struct | field | `plugin_preview_build_in_flight` | `Option<u64>` | 2160 | — | — |
| `WorkspaceWindow` struct | field | `plugin_fault_counts` | `HashMap<String, u8>` | 2161 | — | — |
| `WorkspaceWindow` struct | field | `plugin_session_blocked` | `HashSet<String>` | 2162 | — | — |
| `WorkspaceWindow` struct | field | `plugin_command_picker` | `Option<PluginCommandPicker>` | 2163 | — | — |
| `WorkspaceWindow` struct | field | `pending_transform_preview` | `Option<PendingTransformPreview>` | 2164 | — | — |
| `WorkspaceWindow` struct | field | `transform_diff_list` | `ListState` | 2165 | — | — |
| `WorkspaceWindow` struct | field | `minimap_generation` | `u64` | 2166 | — | — |
| `WorkspaceWindow` struct | field | `minimap_observed_signature` | `Option<(DocumentId, Revision, usize)>` | 2167 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatched_signature` | `Option<(DocumentId, Revision, usize)>` | 2168 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatch_due` | `Option<Instant>` | 2169 | — | — |
| `WorkspaceWindow` struct | field | `minimap_snapshot` | `Option<Arc<MinimapSnapshot>>` | 2170 | — | — |
| `WorkspaceWindow` struct | field | `minimap_texture_cache` | `Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>` | 2171 | — | — |
| `WorkspaceWindow` struct | field | `minimap_interaction_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2172 | — | Exact painted hit surface. Minimap gestures must not borrow editor-list bounds because the |
| `WorkspaceWindow` struct | field | `inline_title_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2175 | — | Exact painted width of the virtual filename row. The inline title reuses the file-tree |
| `WorkspaceWindow` struct | field | `rename_lane_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2181 | — | Exact painted width of the rename lane in whichever file list is on screen. |
| `WorkspaceWindow` struct | field | `minimap_pointer_gesture` | `Option<MinimapPointerGesture>` | 2190 | — | — |
| `WorkspaceWindow` struct | field | `minimap_scroll_generation` | `u64` | 2191 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog` | `FontCatalogWorker` | 2192 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog_loading` | `bool` | 2193 | — | — |
| `WorkspaceWindow` struct | field | `focus_handle` | `FocusHandle` | 2194 | — | — |
| `WorkspaceWindow` struct | field | `tree_list` | `ListState` | 2195 | — | — |
| `WorkspaceWindow` struct | field | `tree_list_ids` | `Vec<FileId>` | 2196 | — | — |
| `WorkspaceWindow` struct | field | `tree_projection_cache` | `Option<TreeProjectionCache>` | 2197 | — | — |
| `WorkspaceWindow` struct | field | `tree_expanded_epoch` | `u64` | 2198 | — | — |
| `WorkspaceWindow` struct | field | `tree_manual_epoch` | `u64` | 2199 | — | — |
| `WorkspaceWindow` struct | field | `flat_manual_epoch` | `u64` | 2200 | — | — |
| `WorkspaceWindow` struct | field | `flat_list` | `ListState` | 2201 | — | — |
| `WorkspaceWindow` struct | field | `flat_list_ids` | `Vec<FileId>` | 2202 | — | — |
| `WorkspaceWindow` struct | field | `flat_preview_cache` | `Rc<RefCell<HashMap<VaultRelativePath, FlatPreviewEntry>>>` | 2203 | — | Cached one-line text previews for the two-line flat list, keyed by relative path. |
| `WorkspaceWindow` struct | field | `flat_preview_in_flight` | `HashSet<VaultRelativePath>` | 2210 | — | The paths whose preview read is currently in flight. |
| `WorkspaceWindow` struct | field | `search_results_list` | `ListState` | 2217 | — | Virtual list backing the sidebar search results. A 500-hit search must not materialize 500 |
| `WorkspaceWindow` struct | field | `search_results_revealed` | `Option<(u64, usize)>` | 2221 | — | The `(result epoch, search.selected)` pair the results list was last scrolled for. Keying… |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal` | `Option<FileId>` | 2225 | — | — |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal_center` | `bool` | 2226 | — | — |
| `WorkspaceWindow` struct | field | `deferred_session_dirty` | `bool` | 2227 | — | A session capture+persist a sidebar scroll handler asked for but may not perform itself. |
| `WorkspaceWindow` struct | field | `pending_replace_undo_reveal` | `Option<ReplaceUndoReveal>` | 2235 | — | Where a single find-bar replacement wrote; consumed by the next Undo (see [`ReplaceUndoRe… |
| `WorkspaceWindow` struct | field | `pending_tree_scroll_restore` | `Option<VaultRelativePath>` | 2237 | — | — |
| `WorkspaceWindow` struct | field | `pending_flat_scroll_restore` | `Option<VaultRelativePath>` | 2238 | — | — |
| `WorkspaceWindow` struct | field | `last_sidebar_view_state_capture` | `Option<Instant>` | 2239 | — | — |
| `WorkspaceWindow` struct | field | `index_health_in_flight` | `bool` | 2240 | — | — |
| `WorkspaceWindow` struct | field | `index_health_due` | `Option<Instant>` | 2241 | — | — |
| `WorkspaceWindow` struct | field | `tree_drag` | `Option<TreeDragState>` | 2242 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_drag` | `Option<ActivityRailDragState>` | 2243 | — | — |
| `WorkspaceWindow` struct | field | `editor_surface` | `Entity<EditorSurface>` | 2244 | — | — |
| `WorkspaceWindow` struct | field | `editor_list` | `ListState` | 2245 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_document` | `Option<DocumentId>` | 2246 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_revision` | `Option<Revision>` | 2247 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_line` | `usize` | 2248 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_spans` | `Vec<Range<SourceOffset>>` | 2249 | — | — |
| `WorkspaceWindow` struct | field | `editor_page_anchors` | `Vec<ListOffset>` | 2250 | — | The page positions a page turn has visited, oldest first. The last entry is where the rea… |
| `WorkspaceWindow` struct | field | `editor_page_turn` | `EditorPageTurn` | 2261 | — | Where the page turn in flight is in its life, or [`EditorPageTurn::Idle`]. |
| `WorkspaceWindow` struct | field | `editor_page_anchor_geometry` | `Option<(f32, f32, f32)>` | 2267 | — | The geometry the page history was built against: `(viewport width, viewport height, row |
| `WorkspaceWindow` struct | field | `vertical_caret_column` | `Option<usize>` | 2275 | — | — |
| `WorkspaceWindow` struct | field | `vertical_caret_x` | `Option<f32>` | 2276 | — | — |
| `WorkspaceWindow` struct | field | `caret_reveal_generation` | `u64` | 2277 | — | Cancels the narrow far-offscreen Enter viewport animation when manual navigation takes |
| `WorkspaceWindow` struct | field | `editor_block_layouts` | `Rc<RefCell<Vec<EditorBlockLayout>>>` | 2280 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows` | `Rc<RefCell<Vec<EditorPointerRowLayout>>>` | 2281 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows_offset` | `Rc<RefCell<Option<ListOffset>>>` | 2282 | — | Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read o… |
| `WorkspaceWindow` struct | field | `spotlight_results_content_height` | `Rc<Cell<f32>>` | 2287 | — | Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous |
| `WorkspaceWindow` struct | field | `ime_document` | `Option<DocumentId>` | 2290 | — | — |
| `WorkspaceWindow` struct | field | `ime_marked_range` | `Option<Range<SourceOffset>>` | 2291 | — | — |
| `WorkspaceWindow` struct | field | `search_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2292 | — | Geometry/drag authority for whichever one-line search field is currently active. Only one |
| `WorkspaceWindow` struct | field | `search_mouse_selection_anchor_utf16` | `Option<usize>` | 2295 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_filter` | `SidebarFilterState` | 2296 | — | The sidebar's name filter. See [`SidebarFilterState`]. |
| `WorkspaceWindow` struct | field | `outline_filter` | `SidebarFilterState` | 2298 | — | The right pane's heading filter, painted in place of the pane's header strip. |
| `WorkspaceWindow` struct | field | `filter_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 2304 | — | Where each filter's text was painted, for point-to-offset mapping, indexed by |
| `WorkspaceWindow` struct | field | `filter_mouse_selection_anchor_utf16` | `[Option<usize>; 2]` | 2312 | — | The UTF-16 offset a filter's drag-selection is anchored at, while the button is held, |
| `WorkspaceWindow` struct | field | `pending_outline_center` | `bool` | 2315 | — | Set when the outline should centre itself on the heading the caret is in, consumed by |
| `WorkspaceWindow` struct | field | `outline_last_active_row` | `Option<usize>` | 2321 | — | The outline row the pane painted as active on the last frame, so "the active heading chan… |
| `WorkspaceWindow` struct | field | `code_copied` | `Option<CodeCopyConfirmation>` | 2327 | — | The code block whose copy control is showing `COPIED`, if any. |
| `WorkspaceWindow` struct | field | `code_copy_token` | `u64` | 2333 | — | Monotone source of [`CodeCopyConfirmation::token`]. |
| `WorkspaceWindow` struct | field | `find_input_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 2335 | — | Hit-test geometry for the find bar's two one-line fields, indexed by `find_field_slot`. |
| `WorkspaceWindow` struct | field | `find_mouse_selection_anchor` | `Option<usize>` | 2340 | — | The fixed end of a find-field drag-selection, in bytes into the focused field. |
| `WorkspaceWindow` struct | field | `git_history_list` | `ListState` | 2342 | — | — |
| `WorkspaceWindow` struct | field | `git_changes_list` | `ListState` | 2343 | — | — |
| `WorkspaceWindow` struct | field | `caret_visible` | `bool` | 2344 | — | — |
| `WorkspaceWindow` struct | field | `next_caret_toggle` | `Instant` | 2345 | — | — |
| `WorkspaceWindow` struct | field | `rename_edit` | `Option<RenameEdit>` | 2346 | — | — |
| `WorkspaceWindow` struct | field | `expected_self_rename` | `Option<ExpectedSelfRename>` | 2347 | — | — |
| `WorkspaceWindow` struct | field | `pending_rename_preview` | `Option<PendingRenamePreview>` | 2348 | — | — |
| `WorkspaceWindow` struct | field | `pending_git_rename` | `Option<PendingGitRenameDecision>` | 2349 | — | — |
| `WorkspaceWindow` struct | field | `git_rename_in_flight` | `Option<GitRenameInFlight>` | 2350 | — | — |
| `WorkspaceWindow` struct | field | `mouse_selection_anchor` | `Option<SourceOffset>` | 2351 | — | — |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll` | `Option<EditorDragAutoscroll>` | 2352 | — | Active drag-selection edge autoscroll, if the pointer is holding at an editor viewport ed… |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll_generation` | `u64` | 2355 | — | — |
| `WorkspaceWindow` struct | field | `context_menu` | `Option<ContextMenuState>` | 2356 | — | — |
| `WorkspaceWindow` struct | field | `media_session` | `MediaSession` | 2357 | — | The host-owned OS media session, and the transport commands it delivers. |
| `WorkspaceWindow` struct | field | `media_session_events` | `Receiver<MediaSessionEvent>` | 2364 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_generation` | `u64` | 2365 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_key` | `Option<String>` | 2366 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_preview` | `Option<(u64, FileTooltipPreview)>` | 2367 | — | Excerpt for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_overlay` | `Option<FileTooltipOverlay>` | 2374 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_open` | `bool` | 2375 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_query` | `String` | 2376 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_utf16` | `Range<usize>` | 2377 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_reversed` | `bool` | 2378 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_marked_range_utf16` | `Option<Range<usize>>` | 2379 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_focused` | `bool` | 2380 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2381 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_plugin_overflow_open` | `bool` | 2382 | — | True while the rail's plugin-overflow popup is open. |
| `WorkspaceWindow` struct | field | `settings_open` | `bool` | 2389 | — | — |
| `WorkspaceWindow` struct | field | `settings_section` | `SettingsSection` | 2390 | — | — |
| `WorkspaceWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 2391 | — | — |
| `WorkspaceWindow` struct | field | `available_fonts` | `Vec<String>` | 2392 | — | — |
| `WorkspaceWindow` struct | field | `font_picker_list` | `ListState` | 2393 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_active` | `bool` | 2394 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_hovered` | `bool` | 2395 | — | True while the pointer is inside the sidebar resize grab band. Tracked separately from |
| `WorkspaceWindow` struct | field | `right_pane_resize_active` | `bool` | 2399 | — | True while the right pane's resize band owns the pointer gesture. |
| `WorkspaceWindow` struct | field | `right_pane_resize_hovered` | `bool` | 2401 | — | See `sidebar_resize_hovered`: the resize cursor must appear on hover as well as mid-drag,… |
| `WorkspaceWindow` struct | field | `right_pane_resize_origin` | `Option<(f32, f32)>` | 2404 | — | `(pointer_x, width)` in logical pixels, captured when the pane drag started. |
| `WorkspaceWindow` struct | field | `outline_list` | `ListState` | 2410 | — | Virtual list backing the right pane's outline. |
| `WorkspaceWindow` struct | field | `outline_list_offsets` | `Vec<usize>` | 2416 | — | Heading offsets currently spliced into `outline_list`, so a re-render can splice only the |
| `WorkspaceWindow` struct | field | `scrollbar_drag` | `Option<ScrollbarDrag>` | 2419 | — | — |
| `WorkspaceWindow` struct | field | `scroll_to_top_generation` | `u64` | 2420 | — | — |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_generation` | `u64` | 2421 | — | Supersedes an in-flight editor scroll tween. |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_request` | `Option<EditorScrollRequest>` | 2427 | — | A source line the next `tick` should animate to, and whether it belongs in the middle of… |
| `WorkspaceWindow` struct | field | `pending_tab_close` | `HashMap<DocumentId, Vec<TabId>>` | 2434 | — | — |
| `WorkspaceWindow` struct | field | `pending_file_operation` | `Option<PendingFileOperation>` | 2435 | — | — |
| `WorkspaceWindow` struct | field | `pending_vault_switch` | `Option<PendingVaultSwitch>` | 2436 | — | — |
| `WorkspaceWindow` struct | field | `external_workspace` | `Option<ExternalWorkspaceSession>` | 2437 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_exports` | `HashSet<DocumentId>` | 2438 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_save_targets` | `HashMap<DocumentId, std::path::PathBuf>` | 2439 | — | — |
| `WorkspaceWindow` struct | field | `external_close_prompt` | `Option<ExternalClosePrompt>` | 2440 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2441 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_discard_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2442 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_export` | `Option<VaultRelativePath>` | 2443 | — | — |
| `WorkspaceWindow` struct | field | `external_existence_checked_at` | `Option<Instant>` | 2444 | — | When the mirror statuses were last re-checked for *existence* only. The check is a `stat`… |
| `WorkspaceWindow` struct | field | `session_dirty_since` | `Option<Instant>` | 2448 | — | — |
| `WorkspaceWindow` struct | field | `last_live_view_state_capture` | `Option<Instant>` | 2449 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_session` | `VaultSession` | 2450 | — | — |
| `WorkspaceWindow` struct | field | `session_write_thread` | `Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>` | 2451 | — | — |
| `WorkspaceWindow` struct | field | `decorations_dirty_since` | `Option<Instant>` | 2452 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_decorations` | `VaultDecorations` | 2453 | — | — |
| `WorkspaceWindow` struct | field | `decorations_write_thread` | `Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>` | 2454 | — | — |
| `WorkspaceWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 2455 | — | — |
| `WorkspaceWindow` struct | field | `_window_activation_subscription` | `gpui::Subscription` | 2456 | — | Re-checks the open document against disk whenever this window becomes active. The vault |
| `LinkDestination` enum | variant | `External` | `(String)` | 2467 | — | A destination the operating system's link handler opens. |
| `LinkDestination` enum | variant | `Vault` | `(VaultRelativePath, String)` | 2469 | — | A vault note, resolved against the tree the way a wikilink is. |
| `RenameWordClass` enum | variant | `Word` | — | 26534 | — | — |
| `RenameWordClass` enum | variant | `Space` | — | 26535 | — | — |
| `RenameWordClass` enum | variant | `Punctuation` | — | 26536 | — | — |
| `EditorScrollbarFrameUnits` struct | field | `total_units` | `f32` | 26552 | — | Whole-document source-line units, from the stable source-unit estimate. |
| `EditorScrollbarFrameUnits` struct | field | `visible_units` | `f32` | 26554 | — | Visible source-line units, always from the stable estimate — see `editor_scrollbar_frame_… |
| `EditorScrollbarFrameUnits` struct | field | `top_units` | `f32` | 26556 | — | Source-line position of the viewport top, from the measured rows when a capture exists. |
| `EditorScrollbarFrameUnits` struct | field | `at_real_bottom` | `bool` | 26558 | — | Whether the document end is genuinely on screen in this frame. |
| `EditorPositionAuthority` enum | variant | `Measured` | — | 26569 | — | The measured rows captured by the previous completed prepaint. |
| `EditorPositionAuthority` enum | variant | `Stable` | — | 26575 | — | The stable source-unit estimate, i.e. the position the app itself last named. |

<a id="f15-mods"></a>

### Modules

#### `caption` — lines 304–304 · 1 lines · 0 items

_No items._

#### `chrome_helpers` — lines 365–365 · 1 lines · 0 items

_No items._

#### `search_helpers` — lines 615–615 · 1 lines · 0 items

_No items._

#### `editor_page_math` — lines 618–618 · 1 lines · 0 items

_No items._

#### `fmt` — lines 649–649 · 1 lines · 0 items

_No items._

#### `external_flat` — lines 652–652 · 1 lines · 0 items

_No items._

#### `text_measure` — lines 669–669 · 1 lines · 0 items

_No items._

#### `landing` — lines 672–672 · 1 lines · 0 items

_No items._

#### `settings` — lines 891–891 · 1 lines · 0 items

_No items._

#### `editor_shaping` — lines 1313–1313 · 1 lines · 0 items

_No items._

#### `plugins` — lines 2473–2473 · 1 lines · 0 items

_No items._

#### `git` — lines 2475–2475 · 1 lines · 0 items

_No items._

#### `read_aloud` — lines 2477–2477 · 1 lines · 0 items

_No items._

#### `table_layout` — lines 25506–25506 · 1 lines · 0 items

_No items._

#### `editor_render` — lines 25509–25509 · 1 lines · 0 items

_No items._

#### `find_helpers` — lines 26520–26520 · 1 lines · 0 items

_No items._

#### `editor_pointer` — lines 26523–26523 · 1 lines · 0 items

_No items._

#### `text_utf16` — lines 26526–26526 · 1 lines · 0 items

_No items._

#### `rename_helpers` — lines 26529–26529 · 1 lines · 0 items

_No items._

#### `editor_scroll` — lines 26539–26539 · 1 lines · 0 items

_No items._

#### `ui_scale` — lines 26542–26542 · 1 lines · 0 items

_No items._

#### `read_aloud_helpers` — lines 26545–26545 · 1 lines · 0 items

_No items._

#### `lifecycle_helpers` — lines 26586–26586 · 1 lines · 0 items

_No items._

#### `vault_paths` — lines 26589–26589 · 1 lines · 0 items

_No items._

#### `tests` (test module) — lines 26592–26593 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration33_table_layout_tests` (test module) — lines 26595–26596 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration27_rename_tests` (test module) — lines 26598–26599 · 2 lines · 0 items

cfg(test)

_No items._

<a id="f15-consts"></a>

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
| 368–373 | — | const | `TOP_CHROME_COLLAPSED_WIDTH` | `const TOP_CHROME_COLLAPSED_WIDTH: f32` | Width of the topbar's left chrome while the sidebar is collapsed. |
| 375–381 | — | const | `SEARCH_MIN_INDEXED_QUERY_CHARS` | `const SEARCH_MIN_INDEXED_QUERY_CHARS: usize` | The shortest query the indexed search is asked to answer. |
| 382–382 | — | const | `GIT_HISTORY_POPUP_GAP` | `const GIT_HISTORY_POPUP_GAP: f32` | — |
| 383–383 | — | const | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | `const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32` | — |
| 388–388 | — | const | `EDITOR_DRAG_AUTOSCROLL_BAND` | `const EDITOR_DRAG_AUTOSCROLL_BAND: f32` | — |
| 389–389 | — | const | `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | `const EDITOR_DRAG_AUTOSCROLL_MAX_STEP: f32` | — |
| 390–390 | — | const | `EDITOR_DRAG_AUTOSCROLL_TICK` | `const EDITOR_DRAG_AUTOSCROLL_TICK: Duration` | — |
| 394–394 | — | const | `EDITOR_LIST_OVERDRAW_PX` | `const EDITOR_LIST_OVERDRAW_PX: f32` | — |
| 398–398 | — | const | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | `const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize` | — |
| 399–399 | — | const | `EDITOR_SHAPED_LINE_CACHE_LIMIT` | `const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize` | — |
| 400–400 | — | const | `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | `const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize` | — |
| 401–403 | — | const | `EDITOR_TABLE_METRICS_CACHE_LIMIT` | `const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize` | How many tables keep their measured column widths between frames. Entries are tiny and a… |
| 404–405 | — | const | `TABLE_CELL_PADDING_X` | `const TABLE_CELL_PADDING_X: f32` | Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom. |
| 406–407 | — | const | `TABLE_CELL_RULE_WIDTH` | `const TABLE_CELL_RULE_WIDTH: f32` | Width of the vertical rule drawn between two rendered table cells, in logical pixels. |
| 408–409 | — | const | `TABLE_ROW_EDGE_WIDTH` | `const TABLE_ROW_EDGE_WIDTH: f32` | Width of the border a table row draws along its own left and right edge, in logical pixel… |
| 410–410 | — | const | `TRANSFORM_PREVIEW_OVERDRAW_PX` | `const TRANSFORM_PREVIEW_OVERDRAW_PX: f32` | — |
| 411–411 | — | const | `GIT_STATUS_DELAY` | `const GIT_STATUS_DELAY: Duration` | — |
| 412–412 | — | const | `GIT_CHANGES_REFRESH_INTERVAL` | `const GIT_CHANGES_REFRESH_INTERVAL: Duration` | — |
| 413–413 | — | const | `GIT_HISTORY_LIMIT` | `const GIT_HISTORY_LIMIT: usize` | — |
| 414–414 | — | const | `MINIMAP_UPDATE_DELAY` | `const MINIMAP_UPDATE_DELAY: Duration` | — |
| 415–415 | — | const | `MINIMAP_RETRY_DELAY` | `const MINIMAP_RETRY_DELAY: Duration` | — |
| 416–416 | — | const | `MINIMAP_AUTO_LINE_THRESHOLD` | `const MINIMAP_AUTO_LINE_THRESHOLD: u32` | — |
| 417–417 | — | const | `MINIMAP_WHEEL_LINE_PX` | `const MINIMAP_WHEEL_LINE_PX: f32` | — |
| 418–418 | — | const | `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | `const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32` | — |
| 419–419 | — | const | `MINIMAP_DRAG_THRESHOLD_PX` | `const MINIMAP_DRAG_THRESHOLD_PX: f32` | — |
| 420–420 | — | const | `SCROLL_TO_TOP_FRAMES` | `const SCROLL_TO_TOP_FRAMES: u8` | — |
| 421–421 | — | const | `SCROLL_TO_TOP_FRAME` | `const SCROLL_TO_TOP_FRAME: Duration` | — |
| 422–431 | — | const | `EDITOR_SCROLL_TWEEN_FRAMES` | `const EDITOR_SCROLL_TWEEN_FRAMES: u8` | An in-document scroll tween. Nine frames of 14 ms is about 126 ms: long enough that the e… |
| 432–432 | — | const | `EDITOR_SCROLL_TWEEN_FRAME` | `const EDITOR_SCROLL_TWEEN_FRAME: Duration` | — |
| 433–447 | — | const | `PAGE_SCROLL_OVERLAP_LINES` | `const PAGE_SCROLL_OVERLAP_LINES: f32` | How much of the previous screen a page turn leaves behind, in **lines of body text**. |
| 448–450 | — | const | `PAGE_SCROLL_HISTORY_LIMIT` | `const PAGE_SCROLL_HISTORY_LIMIT: usize` | How many page positions the history keeps. A reader walks forward and back over a handful… |
| 451–451 | — | const | `BASE_REM_SIZE` | `const BASE_REM_SIZE: f32` | — |
| 452–452 | — | const | `UI_ZOOM_STEP` | `const UI_ZOOM_STEP: f32` | — |
| 453–454 | — | const | `EDITOR_FONT_SIZE_STEP` | `const EDITOR_FONT_SIZE_STEP: f32` | One press of `Cmd+=` / `Cmd+-` while the note text owns the keyboard. |
| 455–457 | — | const | `EDITOR_FONT_SIZE_MIN` | `const EDITOR_FONT_SIZE_MIN: f32` | Bounds shared with the Settings window's editor-font control so the shortcut and the cont… |
| 458–458 | — | const | `EDITOR_FONT_SIZE_MAX` | `const EDITOR_FONT_SIZE_MAX: f32` | — |
| 459–461 | — | const | `FIND_FIELD_FONT_BASE` | `const FIND_FIELD_FONT_BASE: f32` | Base point size of the find bar's one-line fields. Shared by the renderer and the pointer… |
| 463–469 | — | const | `FIND_BAR_STANDARD_WIDTH` | `const FIND_BAR_STANDARD_WIDTH: f32` | The find bar's width when it is not spanning the editor. |
| 470–474 | — | const | `FIND_BAR_MIN_WIDTH` | `const FIND_BAR_MIN_WIDTH: f32` | The narrowest the bar may become. In full width it spans the editor, and on a narrow wind… |
| 475–476 | — | const | `FIND_BAR_EDGE_INSET` | `const FIND_BAR_EDGE_INSET: f32` | How far the full-width bar is inset from the editor's left edge. |
| 477–484 | — | const | `FIND_BAR_WIDEN_STRIP_WIDTH` | `const FIND_BAR_WIDEN_STRIP_WIDTH: f32` | The narrow vertical strip on the bar's left edge that switches its width. |
| 485–489 | — | const | `FIND_BAR_CONTROL_SIZE` | `const FIND_BAR_CONTROL_SIZE: f32` | Size of a square control in the bar's trailing action cluster. |
| 490–491 | — | const | `FIND_BAR_OPTION_SIZE` | `const FIND_BAR_OPTION_SIZE: f32` | Size of an option toggle (`Aa` / `W` / `.*`). |
| 492–498 | — | const | `FIND_BAR_OPTIONS_WIDTH` | `const FIND_BAR_OPTIONS_WIDTH: f32` | The width of the option column. |
| 499–500 | — | const | `FIND_BAR_GAP` | `const FIND_BAR_GAP: f32` | The bar's gap, used both between and inside its rows. |
| 501–503 | — | const | `FIND_BAR_OPTION_GAP` | `const FIND_BAR_OPTION_GAP: f32` | The tighter gap *inside* the option group, so `Aa W .*` reads as one cluster sitting left… |
| 504–508 | — | const | `FIND_BAR_ACTION_WIDTH` | `const FIND_BAR_ACTION_WIDTH: f32` | The width shared by the two text actions (`Find`, `Replace`). |
| 509–510 | — | const | `FIND_BAR_FIELD_COLUMN` | `const FIND_BAR_FIELD_COLUMN: usize` | Which entry of [`FIND_BAR_COLUMNS`] is the flexible text field. |
| 511–533 | — | const | `FIND_BAR_COLUMNS` | `const FIND_BAR_COLUMNS: [f32; 7]` | The find bar's column template, shared by the query row and the replace row. |
| 535–540 | — | const | `FIND_BAR_ALL_WIDTH` | `const FIND_BAR_ALL_WIDTH: f32` | The width of `All`, which spans the query row's last two columns including the gap betwee… |
| 542–547 | — | const | `_` | `const _: ()` | The template's one flexible column has to be the field's. |
| 549–550 | — | const | `FIND_EVENT_TTL` | `const FIND_EVENT_TTL: Duration` | How long a find-local event message replaces the counter before the counter comes back. |
| 552–557 | — | const | `FIND_EVENT_FADE` | `const FIND_EVENT_FADE: Duration` | How long the cross-fade between the counter and an event message takes. |
| 559–564 | — | const | `FIND_COUNT_ALPHA` | `const FIND_COUNT_ALPHA: f32` | The counter block's text alphas. |
| 565–565 | — | const | `FIND_COUNT_EMPTY_ALPHA` | `const FIND_COUNT_EMPTY_ALPHA: f32` | — |
| 566–566 | — | const | `FIND_EVENT_ALPHA` | `const FIND_EVENT_ALPHA: f32` | — |
| 568–575 | — | const | `FIND_REGEX_METACHARACTERS` | `const FIND_REGEX_METACHARACTERS: &[char]` | The characters a regex reads as syntax rather than as text to search for. |
| 577–582 | — | const | `FIND_END_OF_MATCHES_NOTICE` | `const FIND_END_OF_MATCHES_NOTICE: &str` | Shown when a stepper runs into the end of the match set. |
| 583–583 | — | const | `FIND_START_OF_MATCHES_NOTICE` | `const FIND_START_OF_MATCHES_NOTICE: &str` | — |
| 584–590 | — | const | `FIND_COUNT_PENDING_LABEL` | `const FIND_COUNT_PENDING_LABEL: &str` | The counter's reading while the match set does not belong to the note's current revision. |
| 591–593 | — | const | `FIND_NO_MORE_BELOW` | `const FIND_NO_MORE_BELOW: &str` | The same edge, appended to a replacement that did happen. Lower case, because it is the s… |
| 594–594 | — | const | `FIND_NO_MORE_ABOVE` | `const FIND_NO_MORE_ABOVE: &str` | — |
| 596–600 | — | const | `FIND_MATCH_OUTLINE_WIDTH` | `const FIND_MATCH_OUTLINE_WIDTH: f32` | The stroke around a find-bar match in the editor. |
| 601–606 | — | const | `FIND_MATCH_CORNER_RADIUS` | `const FIND_MATCH_CORNER_RADIUS: f32` | The corner radius of a match outline. |
| 608–613 | — | const | `TOOLTIP_PREVIEW_LINE_CHARS` | `const TOOLTIP_PREVIEW_LINE_CHARS: usize` | Characters of a tooltip preview that are assumed to fit on one wrapped line. |
| 621–627 | — | const | `SPINNER_GLYPH_STEP` | `const SPINNER_GLYPH_STEP: Duration` | How long one glyph of the shared `◐◓◑◒` busy indicator stays on screen. |
| 629–637 | — | const | `TREE_LABEL_OPTIONS` | `const TREE_LABEL_OPTIONS: [TreeLabelColor; 7]` | — |
| 639–646 | — | const | `TAB_LABEL_TINT_ALPHA` | `const TAB_LABEL_TINT_ALPHA: f32` | How strongly a tab's colour label tints its ground. |
| 647–647 | — | const | `TAB_LABEL_TINT_ALPHA_ACTIVE` | `const TAB_LABEL_TINT_ALPHA_ACTIVE: f32` | — |
| 780–784 | — | const | `CONTEXT_MENU_SPELLING_ROWS` | `const CONTEXT_MENU_SPELLING_ROWS: usize` | How many corrections the editor's right-click menu offers above Cut/Copy/Paste. |
| 786–794 | — | const | `CONTEXT_MENU_SPELLING_ROW_IDS` | `const CONTEXT_MENU_SPELLING_ROW_IDS: [&str; CONTEXT_MENU_SPELLING_ROWS]` | Stable element ids for the suggestion rows, indexed by row. |
| 975–982 | — | type alias | `SidebarFilterState` | `type SidebarFilterState = FilterField` | The sidebar's name filter and the right pane's heading filter. |
| 2041–2042 | — | const | `CODE_COPY_CONFIRMATION_TTL` | `const CODE_COPY_CONFIRMATION_TTL: Duration` | How long a code block's copy control reads `COPIED` before it goes back to `COPY`. |
| 2044–2049 | — | const | `CODE_COPY_CONTROL_MIN_WIDTH` | `const CODE_COPY_CONTROL_MIN_WIDTH: f32` | The copy control's width, sized for the longer of its two labels. |

<a id="f15-tests"></a>

### Tests

0 test item(s) over 0 lines (0.0%) in 3 test module(s).

| Test module | Lines | Len | Tests | Items |
| --- | --- | ---: | ---: | ---: |
| `tests` | 26592–26593 | 2 | 0 | 0 |
| `iteration33_table_layout_tests` | 26595–26596 | 2 | 0 | 0 |
| `iteration27_rename_tests` | 26598–26599 | 2 | 0 | 0 |

_None._

<a id="f15-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 25513–26276 | 764 | — | &mut self | 31 | 7 | `render` | `impl Render for EditorSurface` |
| 23166–23897 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 24111–24780 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 16379–16901 | 523 | — | &mut self | 28 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 16903–17397 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 22078–22560 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 21113–21584 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 3501–3955 | 455 | — | &mut self | 58 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 19206–19642 | 437 | — | &mut self | 11 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 2480–2875 | 396 | pub | — | 16 | 7 | `new` | `impl WorkspaceWindow` |
| 2877–3196 | 320 | — | &mut self | 44 | 4 | `tick` | `impl WorkspaceWindow` |
| 5399–5710 | 312 | — | &mut self | 53 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 11927–12205 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 26280–26517 | 238 | — | &mut self | 5 | 3 | `render` | `impl Render for WorkspaceWindow` |
| 4507–4735 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 19917–20141 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 4255–4466 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 17542–17729 | 188 | — | &self | 5 | 5 | `render_filter_field` | `impl WorkspaceWindow` |
| 22646–22832 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 20613–20781 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 17731–17896 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | `impl WorkspaceWindow` |
| 19644–19802 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 8187–8337 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 24782–24928 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | `impl WorkspaceWindow` |
| 13734–13879 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 23899–24040 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | `impl WorkspaceWindow` |
| 22934–23074 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | `impl WorkspaceWindow` |
| 8770–8908 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 21661–21793 | 133 | — | &mut self | 1 | 4 | `render_status` | `impl WorkspaceWindow` |
| 8639–8768 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 20984–21111 | 128 | — | &self | 8 | 2 | `render_find_field` | `impl WorkspaceWindow` |
| 13106–13232 | 127 | — | &self | 8 | 5 | `render_file_tooltip_overlay` | `impl WorkspaceWindow` |
| 6200–6322 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 18104–18220 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | `impl WorkspaceWindow` |
| 20372–20488 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 6658–6771 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8474–8586 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 19804–19915 | 112 | — | &mut self | 1 | 3 | `render_topbar` | `impl WorkspaceWindow` |
| 7775–7885 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 9686–9788 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | `impl WorkspaceWindow` |

_Showing 40 of 603 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 16379–16901 | 523 | 11 | 28 | `render_tree` | `impl WorkspaceWindow` |
| 16903–17397 | 495 | 10 | 18 | `render_flat_files` | `impl WorkspaceWindow` |
| 19917–20141 | 225 | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 8770–8908 | 139 | 9 | 16 | `apply_search_result` | `impl WorkspaceWindow` |
| 7048–7142 | 95 | 9 | 16 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 24111–24780 | 670 | 8 | 35 | `render_context_menu` | `impl WorkspaceWindow` |
| 19206–19642 | 437 | 8 | 11 | `render_global_search` | `impl WorkspaceWindow` |
| 11927–12205 | 279 | 8 | 31 | `apply_save_result` | `impl WorkspaceWindow` |
| 4507–4735 | 229 | 8 | 20 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 4255–4466 | 212 | 8 | 33 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 17731–17896 | 166 | 8 | 9 | `render_sidebar` | `impl WorkspaceWindow` |
| 19644–19802 | 159 | 8 | 10 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 20372–20488 | 117 | 8 | 15 | `sync_editor_list` | `impl WorkspaceWindow` |
| 11077–11155 | 79 | 8 | 8 | `start_pending_editor_scroll_tween` | `impl WorkspaceWindow` |
| 14323–14375 | 53 | 8 | 6 | `on_save_note` | `impl WorkspaceWindow` |
| 20267–20315 | 49 | 8 | 5 | `page_control` | `impl WorkspaceWindow` |
| 25513–26276 | 764 | 7 | 31 | `render` | `impl Render for EditorSurface` |
| 22078–22560 | 483 | 7 | 41 | `render_spotlight` | `impl WorkspaceWindow` |
| 3501–3955 | 455 | 7 | 58 | `apply_event` | `impl WorkspaceWindow` |
| 2480–2875 | 396 | 7 | 16 | `new` | `impl WorkspaceWindow` |
| 5963–6064 | 102 | 7 | 10 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 4160–4253 | 94 | 7 | 13 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 15201–15278 | 78 | 7 | 9 | `spawn_create_with_parent` | `impl WorkspaceWindow` |
| 12328–12402 | 75 | 7 | 4 | `spawn_workspace_switch` | `impl WorkspaceWindow` |
| 5895–5939 | 45 | 7 | 4 | `animate_far_offscreen_enter_to_caret` | `impl WorkspaceWindow` |
| 6368–6404 | 37 | 7 | 6 | `default_rename_stem` | `impl WorkspaceWindow` |
| 20613–20781 | 169 | 6 | 16 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 22934–23074 | 141 | 6 | 3 | `render_font_picker` | `impl WorkspaceWindow` |
| 18104–18220 | 117 | 6 | 5 | `render_outline_pane` | `impl WorkspaceWindow` |
| 6658–6771 | 114 | 6 | 14 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 16283–16377 | 95 | 6 | 13 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 20490–20558 | 69 | 6 | 6 | `scroll_editor_to_top` | `impl WorkspaceWindow` |
| 14044–14101 | 58 | 6 | 3 | `animate_editor_scroll_to_progress` | `impl WorkspaceWindow` |
| 7215–7256 | 42 | 6 | 4 | `begin_search_input_pointer` | `impl WorkspaceWindow` |
| 7416–7457 | 42 | 6 | 4 | `begin_filter_pointer` | `impl WorkspaceWindow` |
| 3210–3243 | 34 | 6 | 1 | `confirm_code_copy` | `impl WorkspaceWindow` |
| 15343–15375 | 33 | 6 | 3 | `save_copy` | `impl WorkspaceWindow` |
| 3261–3288 | 28 | 6 | 2 | `drain_open_requests` | `impl WorkspaceWindow` |
| 14847–14867 | 21 | 6 | 6 | `on_paste_plain_text` | `impl WorkspaceWindow` |
| 14868–14887 | 20 | 6 | 6 | `on_select_all` | `impl WorkspaceWindow` |

_Showing 40 of 603 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 3501–3955 | 455 | 58 | 59 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 5399–5710 | 312 | 53 | 54 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 2877–3196 | 320 | 44 | 45 | 4 | `tick` | `impl WorkspaceWindow` |
| 22078–22560 | 483 | 41 | 42 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 24111–24780 | 670 | 35 | 36 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 4255–4466 | 212 | 33 | 34 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 25513–26276 | 764 | 31 | 32 | 7 | `render` | `impl Render for EditorSurface` |
| 11927–12205 | 279 | 31 | 32 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 6200–6322 | 123 | 29 | 30 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 16379–16901 | 523 | 28 | 29 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 7775–7885 | 111 | 22 | 23 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 4507–4735 | 229 | 20 | 21 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 21113–21584 | 472 | 19 | 20 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 16903–17397 | 495 | 18 | 19 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 23166–23897 | 732 | 17 | 18 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 2480–2875 | 396 | 16 | 17 | 7 | `new` | `impl WorkspaceWindow` |
| 20613–20781 | 169 | 16 | 17 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 8770–8908 | 139 | 16 | 17 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 7048–7142 | 95 | 16 | 17 | 9 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 8639–8768 | 130 | 15 | 16 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 20372–20488 | 117 | 15 | 16 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 13734–13879 | 146 | 14 | 15 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 6658–6771 | 114 | 14 | 15 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8474–8586 | 113 | 14 | 15 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 6892–6962 | 71 | 14 | 15 | 2 | `handle_global_search_key` | `impl WorkspaceWindow` |
| 9482–9537 | 56 | 14 | 15 | 4 | `handle_find_key` | `impl WorkspaceWindow` |
| 16283–16377 | 95 | 13 | 14 | 6 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 4160–4253 | 94 | 13 | 14 | 7 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 22646–22832 | 187 | 12 | 13 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 8187–8337 | 151 | 12 | 13 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 12688–12788 | 101 | 12 | 13 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 25240–25334 | 95 | 12 | 13 | 3 | `replace_and_mark_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 19206–19642 | 437 | 11 | 12 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 9686–9788 | 103 | 11 | 12 | 3 | `apply_find_replacement` | `impl WorkspaceWindow` |
| 25167–25238 | 72 | 11 | 12 | 4 | `replace_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 8434–8472 | 39 | 11 | 12 | 2 | `execute_spotlight_command` | `impl WorkspaceWindow` |
| 19917–20141 | 225 | 10 | 11 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 19644–19802 | 159 | 10 | 11 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 5963–6064 | 102 | 10 | 11 | 7 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 6438–6532 | 95 | 10 | 11 | 2 | `commit_rename` | `impl WorkspaceWindow` |

_Showing 40 of 603 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 6438–6532 | 95 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 1538–1576 | 39 | 2 | `get_or_insert_with` | `impl EditorPreparedBlockCache` |
| 1610–1645 | 36 | 2 | `get_or_insert_with` | `impl EditorShapedLineCache` |
| 1679–1714 | 36 | 2 | `get_or_insert_with` | `impl EditorNumberShapeCache` |
| 4507–4735 | 229 | 1 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 15463–15522 | 60 | 1 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 15539–15597 | 59 | 1 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 6609–6623 | 15 | 1 | `advance_pending_file_operation` | `impl WorkspaceWindow` |
| 12300–12314 | 15 | 1 | `advance_pending_vault_switch` | `impl WorkspaceWindow` |

<a id="f15-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

603 node(s), 1088 resolved edge(s). 4900 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `show_notice` | 3203 | method | 38 | `tick`, `apply_event`, `handle_external_deltas`, `navigate_to_file`, `navigate_history` |
| `reset_caret_blink` | 3198 | method | 29 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `begin_editor_selection` |
| `editor_is_historical_preview` | 11798 | method | 21 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `begin_editor_selection`, `begin_editor_click_selection`, `extend_editor_selection` |
| `mark_session_dirty` | 15453 | method | 19 | `apply_event`, `apply_reconciled_vault`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow` |
| `search_accepts_platform_input` | 7144 | method | 16 | `update_search_input_drag`, `on_undo`, `on_redo`, `on_copy`, `on_cut` |
| `vault_switcher_accepts_platform_input` | 6964 | method | 15 | `on_key_down`, `zoom_shortcut_targets_editor`, `on_copy`, `on_cut`, `on_paste` |
| `persist_app_settings` | 12828 | method | 15 | `toggle_loose_search`, `set_editor_font_size`, `toggle_reading_mode`, `toggle_show_markdown_source`, `toggle_read_only_mode` |
| `active_filter_target` | 7320 | method | 14 | `on_key_down`, `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text` |
| `normalized_search_input_utf16_range` | 7159 | method | 13 | `search_input_caret_utf16`, `begin_search_input_pointer`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `filter_field` | 7305 | method | 12 | `active_filter_target`, `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`, `update_filter_drag` |
| `filter_field_mut` | 7313 | method | 12 | `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `move_filter_caret` |
| `find_accepts_platform_input` | 9790 | method | 12 | `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text`, `on_select_all` |
| `editor_is_read_only` | 10505 | method | 12 | `toggle_task_checkbox_at`, `on_key_down`, `editor_accepts_platform_input`, `apply_spell_popup_result`, `apply_find_replacement` |
| `invalidate_search_dispatch` | 7937 | method | 11 | `search_query_mutated`, `close_spotlight`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `persist_vault_metadata` | 12790 | method | 10 | `apply_event`, `ensure_manual_tree_order_seeded`, `ensure_manual_flat_file_order_seeded`, `rewrite_vault_metadata_path_prefix`, `remove_vault_metadata_path_prefix` |
| `sync_reveal_to_active_cursor` | 5804 | method | 9 | `toggle_task_checkbox_at`, `on_key_down`, `platform_edit_applied`, `apply_markdown_wrap`, `apply_markdown_separator` |
| `refresh_spotlight_fast` | 8187 | method | 9 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `editor_focus_mode_active` | 20173 | method | 9 | `navigate_to_file`, `maybe_dispatch_minimap`, `minimap_should_reserve`, `persist_vault_presentation`, `render_topbar` |
| `normalized_vault_switcher_utf16_range` | 6968 | method | 8 | `vault_switcher_caret_utf16`, `replace_vault_switcher_text`, `handle_vault_switcher_key`, `vault_switcher_selected_text`, `text_for_range` |
| `queue_save` | 11876 | method | 8 | `begin_file_operation`, `maybe_autosave`, `apply_save_result`, `request_vault_switch`, `on_save_note` |
| `scrollbar_metrics` | 13734 | method | 8 | `minimap_scroll_progress`, `begin_minimap_gesture`, `update_minimap_drag`, `begin_scrollbar_drag`, `jump_scrollbar_from_pointer` |
| `show_read_only_edit_notice` | 10532 | method | 7 | `on_key_down`, `apply_spell_popup_result`, `apply_find_replacement`, `cut_editor_selection`, `paste_editor_clipboard_inner` |
| `show_find_event` | 3245 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `apply_find_replacement`, `apply_find_result` |
| `capture_active_view_state` | 4918 | method | 6 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `commit_rename` | 6438 | method | 6 | `on_tree_click`, `open_tree_context_menu`, `handle_rename_key`, `on_quick_open`, `activate_global_search` |
| `release_filter_fields` | 7405 | method | 6 | `begin_search_input_pointer`, `open_find_in_file`, `open_find_replace`, `on_quick_open`, `activate_global_search` |
| `refresh_global_search_fast` | 8339 | method | 6 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `live_find_matches` | 9830 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `navigate_find_match`, `reveal_find_match` |
| `navigate_to_file` | 4774 | method | 5 | `apply_event`, `spawn_open_note`, `activate_search_selection`, `open_link_at`, `activate_search_result_row` |
| `restore_active_view_state` | 5006 | method | 5 | `apply_event`, `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `platform_edit_applied` | 5759 | method | 5 | `replace_spelling`, `apply_find_replacement`, `paste_editor_clipboard_inner`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `replace_vault_switcher_text` | 6999 | method | 5 | `handle_vault_switcher_key`, `cut_vault_switcher_selection`, `paste_vault_switcher_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `search_input_caret_utf16` | 7167 | method | 5 | `search_input_utf16_for_point`, `update_search_input_drag`, `delete_search_input_text`, `render_global_search`, `render_spotlight` |
| `set_search_input_selection` | 7181 | method | 5 | `begin_search_input_pointer`, `update_search_input_drag`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `replace_search_input_text` | 7702 | method | 5 | `delete_search_input_text`, `cut_search_input_selection`, `paste_search_input_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `reset_minimap_for_navigation` | 10550 | method | 5 | `reload_document_preserving_view`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history` |
| `apply_markdown_wrap` | 14429 | method | 5 | `on_key_down`, `on_toggle_bold`, `on_toggle_italic`, `on_toggle_strikethrough`, `on_toggle_inline_code` |
| `schedule_session_write` | 15444 | method | 5 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `mark_session_dirty`, `capture_sidebar_view_state_if_changed`, `finish_scroll_editor_to_top` |
| `request_sidebar_reveal_for_active_file` | 15710 | method | 5 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `enter_sidebar_file_view`, `close_tab` |
| `ensure_note_loaded` | 4737 | method | 4 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |

_Showing 40 of 85 — raise `--max-rows` for the rest._

_11 name(s) reached the caller threshold but are defined more than once (`next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `new`, `new`), so their
in-degree describes the name rather than any one function. They are listed under the
collisions below instead._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

| Name | Lines | Len | Callees | Calls (sample) |
| --- | --- | ---: | ---: | --- |
| `render` | 26280–26517 | 238 | 59 | `editor_focus_mode_active`, `on_close_tab`, `on_copy`, `on_cut`, `on_find_in_file`, `on_insert_separator` |
| `tick` | 2877–3196 | 320 | 30 | `apply_deferred_session_dirty`, `apply_event`, `apply_find_result`, `apply_minimap_result`, `apply_save_result`, `apply_search_highlight_result` |
| `on_key_down` | 5399–5710 | 312 | 26 | `active_caret_is_far_offscreen`, `active_filter_target`, `animate_far_offscreen_enter_to_caret`, `apply_markdown_wrap`, `cancel_pending_caret_reveal`, `close_find_in_file` |
| `apply_event` | 3501–3955 | 455 | 16 | `advance_pending_file_operation`, `apply_pending_search_jump`, `apply_reconciled_vault`, `begin_rename_on`, `close_pending_tabs_for_document`, `expand_tree_ancestors_for_file` |
| `apply_save_result` | 11927–12205 | 279 | 13 | `advance_pending_file_operation`, `advance_pending_vault_switch`, `cancel_pending_file_operation_for`, `cancel_pending_vault_switch_for`, `close_pending_tabs_for_document`, `confirm_external_close_save` |
| `navigate_to_file` | 4774–4824 | 51 | 12 | `apply_pending_search_jump`, `capture_active_view_state`, `editor_focus_mode_active`, `ensure_note_loaded`, `mark_session_dirty`, `persist_vault_presentation` |
| `execute_spotlight_command` | 8434–8472 | 39 | 11 | `close_spotlight`, `enter_current_file_spotlight_scope`, `mark_session_dirty`, `on_new_folder`, `on_new_note`, `on_open_settings` |
| `render_sidebar` | 17731–17896 | 166 | 11 | `collapse_tree_button`, `new_folder_button`, `new_note_button`, `render_flat_files`, `render_global_search`, `render_sidebar_filter` |
| `prepare_editor_surface` | 20613–20781 | 169 | 11 | `cancel_pending_caret_reveal`, `centre_editor_list_on_top`, `centred_scroll_row_offset`, `document_language_for_path`, `editor_block_for_offset`, `ensure_active_caret_visible_after_edit` |
| `replace_text_in_range` | 25167–25238 | 72 | 11 | `active_filter_target`, `editor_is_read_only`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text`, `replace_find_text` |
| `replace_and_mark_text_in_range` | 25240–25334 | 95 | 11 | `active_filter_target`, `editor_is_read_only`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text`, `replace_find_text` |
| `handle_spotlight_key` | 7775–7885 | 111 | 10 | `activate_search_selection`, `apply_search_input_history`, `close_spotlight`, `delete_search_input_text`, `enter_current_file_spotlight_scope`, `enter_spotlight_scope` |
| `on_copy` | 14793–14810 | 18 | 10 | `active_filter_target`, `copy_editor_selection`, `copy_filter_selection`, `copy_find_selection`, `copy_rename_selection`, `copy_search_input_selection` |
| `on_cut` | 14811–14828 | 18 | 10 | `active_filter_target`, `cut_editor_selection`, `cut_filter_selection`, `cut_find_selection`, `cut_rename_selection`, `cut_search_input_selection` |
| `on_paste` | 14829–14846 | 18 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_paste_plain_text` | 14847–14867 | 21 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard_literal`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_select_all` | 14868–14887 | 20 | 10 | `active_filter_target`, `find_accepts_platform_input`, `search_accepts_platform_input`, `select_all_editor`, `select_all_filter`, `select_all_find` |

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `compact_lru_if_needed` | 3 | ambiguous | impl EditorPreparedBlockCache:1578, impl EditorShapedLineCache:1647, impl EditorNumberShapeCache:1716 |
| `get_or_insert_with` | 3 | ambiguous | impl EditorPreparedBlockCache:1538, impl EditorShapedLineCache:1610, impl EditorNumberShapeCache:1679 |
| `new` | 2 | ambiguous | impl EditorSurface:1766, impl WorkspaceWindow:2480 |
| `next_stamp` | 3 | ambiguous | impl EditorPreparedBlockCache:1533, impl EditorShapedLineCache:1605, impl EditorNumberShapeCache:1674 |
| `prune` | 3 | ambiguous | impl EditorPreparedBlockCache:1586, impl EditorShapedLineCache:1655, impl EditorNumberShapeCache:1724 |
| `render` | 4 | ambiguous | impl Render for ControlTooltip:1873, impl Render for TtsRenderQueueTooltip:1920, impl Render for EditorSurface:25513, impl Render for WorkspaceWindow:26280 |
| `title` | 2 | ambiguous | impl SettingsSection:832, impl FontSettingTarget:881 |

**Isolated** — 33 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `title` | method | 832–843 | — | `impl SettingsSection` |
| `preference` | method | 845–856 | — | `impl SettingsSection` |
| `title` | method | 881–888 | — | `impl FontSettingTarget` |
| `source` | method | 1005–1012 | — | `impl FileOperationKind` |
| `progress_message` | method | 1014–1021 | — | `impl FileOperationKind` |
| `index_for_position` | method | 1271–1291 | — | `impl EditorTextLayout` |
| `block` | method | 1308–1310 | — | `impl EditorBlockLayout` |
| `get` | method | 1499–1511 | — | `impl EditorTableMetricsCache` |
| `insert` | method | 1513–1529 | — | `impl EditorTableMetricsCache` |
| `confirm_code_copy` | method | 3210–3243 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6773–6786 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6851–6866 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7289–7291 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7483–7485 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 9927–9940 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 10151–10155 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 10823–10844 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 11809–11836 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 12656–12668 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 12670–12686 | — | `impl WorkspaceWindow` |
| `attach_file_tooltip_preview` | method | 13016–13037 | — | `impl WorkspaceWindow` |
| `end_file_tooltip` | method | 13039–13054 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 13296–13302 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 13304–13307 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 13321–13333 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 13404–13412 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 13420–13434 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 15778–15826 | — | `impl WorkspaceWindow` |
| `cancel_external_close_prompt` | method | 16213–16222 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 17444–17450 | — | `impl WorkspaceWindow` |
| `update_activity_rail_drag` | method | 17452–17468 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 20582–20611 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 25501–25503 | — | `impl Focusable for WorkspaceWindow` |

</details>

<a id="f15-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 560 | 858–26517 | 23432 | 88.1% | `from_preference`, `plugin_manifest_color`, `len`, `line_height` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 560 items**

- `from_preference` — 858–869
- `plugin_manifest_color` — 894–908
- `len` — 1056–1061
- `line_height` — 1063–1068
- `bounds` — 1070–1077
- `position_for_index` — 1079–1091
- `starts_a_wrapped_row` — 1093–1114
- `caret_position_for_index` — 1116–1131
- `spoken_row_extent` — 1133–1185
- `range_row_rects` — 1187–1269
- `text` — 1370–1378
- `next_stamp` — 1533–1536
- `get_or_insert_with` — 1538–1576
- `compact_lru_if_needed` — 1578–1584
- `prune` — 1586–1601
- `next_stamp` — 1605–1608
- `get_or_insert_with` — 1610–1645
- `compact_lru_if_needed` — 1647–1653
- `prune` — 1655–1670
- `next_stamp` — 1674–1677
- `get_or_insert_with` — 1679–1714
- `compact_lru_if_needed` — 1716–1722
- `prune` — 1724–1739
- `new` — 1766–1783
- `projection_generation` — 1785–1795
- `typography_generation` — 1797–1817
- `editor_text_metrics` — 1819–1856
- `render` — 1873–1885
- `render` — 1920–1940
- `new` — 2480–2875
- `tick` — 2877–3196
- `reset_caret_blink` — 3198–3201
- `show_notice` — 3203–3208
- `show_find_event` — 3245–3259
- `drain_open_requests` — 3261–3288
- `spawn_import_external_paths` — 3290–3338
- `vault_display_name` — 3381–3390
- `drain_media_session_events` — 3392–3430
- `sync_media_session` — 3432–3489
- `active_document_file_name` — 3491–3499
- `apply_event` — 3501–3955
- `apply_reconciled_vault` — 3957–4029
- `request_external_observation` — 4031–4047
- `revalidate_active_document_on_activation` — 4049–4072
- `reload_document_preserving_view` — 4074–4122
- `revalidate_loaded_documents_from_hints` — 4124–4158
- `handle_external_deltas` — 4160–4253
- `reindex_vault_deltas` — 4255–4466
- `expected_search_index_files` — 4468–4505
- `maybe_reconcile_index_health` — 4507–4735
- `ensure_note_loaded` — 4737–4772
- `navigate_to_file` — 4774–4824
- `spawn_open_note` — 4826–4829
- `open_empty_tab` — 4831–4843
- `activate_tab_flow` — 4845–4876
- `navigate_history` — 4878–4916
- `capture_active_view_state` — 4918–4949
- `capture_live_view_state_if_changed` — 4951–5004
- `restore_active_view_state` — 5006–5054
- `on_tree_click` — 5056–5086
- _… and 500 more_

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 41 | 6828 | 31.2% | 13106–24949 |
| `apply_…` | 22 | 1572 | 7.2% | 3501–22890 |
| `maybe_…` | 9 | 721 | 3.3% | 4507–15597 |
| `editor_…` | 31 | 716 | 3.3% | 5286–20177 |
| `on_…` | 42 | 708 | 3.2% | 5056–15379 |
| `handle_…` | 9 | 646 | 2.9% | 4160–9537 |
| `begin_…` | 20 | 589 | 2.7% | 5177–20956 |
| `request_…` | 16 | 502 | 2.3% | 4031–16211 |
| `new_…` | 3 | 454 | 2.1% | 2480–18842 |
| `spawn_…` | 9 | 385 | 1.8% | 3290–16109 |
| `sync_…` | 10 | 374 | 1.7% | 3432–20488 |
| `tick_…` | 2 | 355 | 1.6% | 2877–5372 |
| `replace_…` | 8 | 289 | 1.3% | 6999–9925 |
| `reveal_…` | 9 | 278 | 1.3% | 3348–19183 |
| `toggle_…` | 18 | 250 | 1.1% | 5088–20244 |
| `update_…` | 10 | 246 | 1.1% | 5297–20982 |
| `scroll_…` | 7 | 236 | 1.1% | 10157–20611 |
| `refresh_…` | 3 | 230 | 1.0% | 8150–8381 |
| `activate_…` | 5 | 227 | 1.0% | 4845–19204 |
| `prepare_…` | 2 | 220 | 1.0% | 19068–20781 |
| `reindex_…` | 1 | 212 | 1.0% | 4255–4466 |
| `finish_…` | 6 | 211 | 1.0% | 5732–20580 |
| `rail_…` | 6 | 211 | 1.0% | 18548–21894 |
| `set_…` | 11 | 173 | 0.8% | 6990–22878 |
| `minimap_…` | 9 | 167 | 0.8% | 10665–11678 |
| `capture_…` | 5 | 163 | 0.7% | 4918–16084 |
| `move_…` | 7 | 161 | 0.7% | 6066–15068 |
| `open_…` | 9 | 160 | 0.7% | 4831–13294 |
| `scrollbar_…` | 2 | 160 | 0.7% | 11637–13879 |
| `navigate_…` | 3 | 141 | 0.6% | 4774–10130 |
| `search_…` | 10 | 133 | 0.6% | 7144–14689 |
| `confirm_…` | 2 | 129 | 0.6% | 3210–16377 |
| `settings_…` | 4 | 128 | 0.6% | 22892–23164 |
| `find_…` | 7 | 117 | 0.5% | 9467–20925 |
| `page_…` | 2 | 116 | 0.5% | 11185–20315 |
| `animate_…` | 2 | 103 | 0.5% | 5895–14101 |
| `paste_…` | 8 | 101 | 0.5% | 6347–14774 |
| `close_…` | 6 | 99 | 0.5% | 7916–15409 |
| `ensure_…` | 5 | 98 | 0.4% | 4737–12465 |
| `right_…` | 5 | 96 | 0.4% | 13344–18356 |
| `commit_…` | 1 | 95 | 0.4% | 6438–6532 |
| `status_…` | 3 | 92 | 0.4% | 18358–21659 |
| `place_…` | 2 | 88 | 0.4% | 12538–12626 |
| `cut_…` | 6 | 79 | 0.4% | 6335–14705 |
| `start_…` | 1 | 79 | 0.4% | 11077–11155 |
| `queue_…` | 3 | 75 | 0.3% | 5823–16269 |
| `restore_…` | 3 | 75 | 0.3% | 5006–16023 |
| `active_…` | 4 | 74 | 0.3% | 3491–9115 |
| `sidebar_…` | 4 | 74 | 0.3% | 7335–18546 |
| `reload_…` | 2 | 73 | 0.3% | 4074–15337 |
| `remove_…` | 2 | 70 | 0.3% | 12507–16188 |
| `drain_…` | 2 | 67 | 0.3% | 3261–3430 |
| `collapse_…` | 1 | 63 | 0.3% | 18460–18522 |
| `enter_…` | 3 | 63 | 0.3% | 8383–12899 |
| `focus_…` | 3 | 62 | 0.3% | 6406–20881 |
| `show_…` | 5 | 61 | 0.3% | 3203–12873 |
| `top_…` | 1 | 60 | 0.3% | 18844–18903 |
| `revalidate_…` | 2 | 59 | 0.3% | 4049–4158 |
| `copy_…` | 6 | 57 | 0.3% | 6324–14697 |
| `end_…` | 7 | 55 | 0.3% | 5281–14145 |
| `filter_…` | 5 | 55 | 0.3% | 7305–7386 |
| `cancel_…` | 5 | 52 | 0.2% | 5845–16222 |
| `edit_…` | 1 | 51 | 0.2% | 14888–14938 |
| `arm_…` | 2 | 50 | 0.2% | 6637–13966 |
| `select_…` | 6 | 50 | 0.2% | 6359–14791 |
| `install_…` | 1 | 49 | 0.2% | 15778–15826 |
| `persist_…` | 3 | 47 | 0.2% | 12790–12838 |
| `record_…` | 1 | 46 | 0.2% | 11525–11570 |
| `external_…` | 2 | 44 | 0.2% | 8031–8110 |
| `extend_…` | 2 | 43 | 0.2% | 5257–5397 |
| `live_…` | 2 | 42 | 0.2% | 9830–11836 |
| `clear_…` | 4 | 41 | 0.2% | 7518–10078 |
| `spell_…` | 1 | 41 | 0.2% | 9117–9157 |
| `execute_…` | 1 | 39 | 0.2% | 8434–8472 |
| `rewrite_…` | 1 | 39 | 0.2% | 12467–12505 |
| `expected_…` | 1 | 38 | 0.2% | 4468–4505 |
| `default_…` | 1 | 37 | 0.2% | 6368–6404 |
| `detach_…` | 1 | 37 | 0.2% | 16111–16147 |
| `ordered_…` | 2 | 37 | 0.2% | 17399–17436 |
| `vault_…` | 4 | 36 | 0.2% | 3381–14641 |
| `reobserve_…` | 1 | 34 | 0.2% | 8069–8102 |
| `centre_…` | 2 | 33 | 0.2% | 10903–18102 |
| `save_…` | 1 | 33 | 0.2% | 15343–15375 |
| `jump_…` | 1 | 31 | 0.1% | 13905–13935 |
| `zoom_…` | 1 | 31 | 0.1% | 10369–10399 |
| `advance_…` | 2 | 30 | 0.1% | 6609–12314 |
| `tree_…` | 1 | 30 | 0.1% | 18429–18458 |
| `history_…` | 1 | 29 | 0.1% | 20342–20370 |
| `keep_…` | 1 | 29 | 0.1% | 15280–15308 |
| `disable_…` | 1 | 28 | 0.1% | 15732–15759 |
| `reconcile_…` | 1 | 27 | 0.1% | 12628–12654 |
| `reorder_…` | 1 | 27 | 0.1% | 17498–17524 |
| `centred_…` | 1 | 26 | 0.1% | 10876–10901 |
| `delete_…` | 2 | 26 | 0.1% | 7510–7773 |
| `expand_…` | 1 | 26 | 0.1% | 15683–15708 |
| `platform_…` | 1 | 25 | 0.1% | 5759–5783 |
| `markdown_…` | 1 | 24 | 0.1% | 14404–14427 |
| `discard_…` | 1 | 23 | 0.1% | 16224–16246 |
| `resolve_…` | 1 | 23 | 0.1% | 10041–10063 |
| `attach_…` | 1 | 22 | 0.1% | 13016–13037 |
| `display_…` | 3 | 22 | 0.1% | 8112–8148 |
| `current_…` | 2 | 21 | 0.1% | 7887–11851 |
| `document_…` | 2 | 20 | 0.1% | 8118–16093 |
| `adjust_…` | 1 | 19 | 0.1% | 22843–22861 |
| `schedule_…` | 2 | 18 | 0.1% | 15444–15533 |
| `settle_…` | 1 | 18 | 0.1% | 11584–11601 |
| `managed_…` | 1 | 17 | 0.1% | 16248–16264 |
| `rebase_…` | 1 | 17 | 0.1% | 5741–5757 |
| `accept_…` | 1 | 15 | 0.1% | 7964–7978 |
| `cycle_…` | 1 | 15 | 0.1% | 15159–15173 |
| `flat_…` | 1 | 14 | 0.1% | 15891–15904 |
| `normalized_…` | 2 | 14 | 0.1% | 6968–7165 |
| `keystroke_…` | 1 | 13 | 0.1% | 10518–10530 |
| `reset_…` | 2 | 13 | 0.1% | 3198–10558 |
| `mark_…` | 2 | 12 | 0.1% | 15453–15537 |
| `invalidate_…` | 1 | 11 | 0.1% | 7937–7947 |
| `is_…` | 1 | 10 | 0.0% | 8020–8029 |
| `leave_…` | 1 | 10 | 0.0% | 8423–8432 |
| `release_…` | 1 | 10 | 0.0% | 7405–7414 |
| `context_…` | 1 | 9 | 0.0% | 15191–15199 |
| `formatting_…` | 1 | 9 | 0.0% | 14394–14402 |
| `prune_…` | 1 | 9 | 0.0% | 15411–15419 |
| `step_…` | 1 | 9 | 0.0% | 10401–10409 |
| `font_…` | 1 | 8 | 0.0% | 22834–22841 |
| `insert_…` | 1 | 8 | 0.0% | 9893–9900 |
| `file_…` | 1 | 7 | 0.0% | 3340–3346 |
| `caret_…` | 1 | 6 | 0.0% | 9630–9635 |
| `activity_…` | 1 | 5 | 0.0% | 17438–17442 |
| `stop_…` | 1 | 3 | 0.0% | 5374–5376 |

<a id="f15-docs"></a>

### Documentation coverage

274 / 853 (32.1%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 1 | 0 | 0.0% | 0 |
| method | 602 | 197 | 32.7% | 1337 |
| struct | 55 | 12 | 21.8% | 65 |
| enum | 17 | 3 | 17.6% | 17 |
| type alias | 2 | 2 | 100.0% | 12 |
| impl | 12 | 0 | 0.0% | 0 |
| trait impl | 7 | 0 | 0.0% | 0 |
| const | 130 | 60 | 46.2% | 279 |
| mod | 27 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 2068–2460 | pub | struct | `WorkspaceWindow` | — |
| 2480–2875 | pub | method | `new` | `impl WorkspaceWindow` |
| 26526–26526 | pub(crate) | mod | `text_utf16` | — |

**Undocumented methods of `impl WorkspaceWindow`** — 361 of 553 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 2480–2875 | 396 | `new` |
| 2877–3196 | 320 | `tick` |
| 3198–3201 | 4 | `reset_caret_blink` |
| 3203–3208 | 6 | `show_notice` |
| 3501–3955 | 455 | `apply_event` |
| 3957–4029 | 73 | `apply_reconciled_vault` |
| 4031–4047 | 17 | `request_external_observation` |
| 4074–4122 | 49 | `reload_document_preserving_view` |
| 4124–4158 | 35 | `revalidate_loaded_documents_from_hints` |
| 4160–4253 | 94 | `handle_external_deltas` |
| 4255–4466 | 212 | `reindex_vault_deltas` |
| 4468–4505 | 38 | `expected_search_index_files` |
| 4507–4735 | 229 | `maybe_reconcile_index_health` |
| 4737–4772 | 36 | `ensure_note_loaded` |
| 4774–4824 | 51 | `navigate_to_file` |
| 4826–4829 | 4 | `spawn_open_note` |
| 4831–4843 | 13 | `open_empty_tab` |
| 4845–4876 | 32 | `activate_tab_flow` |
| 4878–4916 | 39 | `navigate_history` |
| 4918–4949 | 32 | `capture_active_view_state` |
| 4951–5004 | 54 | `capture_live_view_state_if_changed` |
| 5006–5054 | 49 | `restore_active_view_state` |
| 5056–5086 | 31 | `on_tree_click` |
| 5088–5101 | 14 | `toggle_tree_folder` |
| 5103–5118 | 16 | `on_tree_double_click` |
| 5120–5126 | 7 | `open_context_menu` |
| 5128–5142 | 15 | `open_tree_context_menu` |
| 5144–5175 | 32 | `toggle_task_checkbox_at` |
| 5177–5216 | 40 | `begin_editor_selection` |
| 5218–5255 | 38 | `begin_editor_click_selection` |
| 5257–5279 | 23 | `extend_editor_selection` |
| 5281–5284 | 4 | `end_editor_selection` |
| 5374–5376 | 3 | `stop_editor_drag_autoscroll` |
| 5399–5710 | 312 | `on_key_down` |
| 5712–5730 | 19 | `editor_accepts_platform_input` |
| 5732–5739 | 8 | `finish_ime_composition` |
| 5741–5757 | 17 | `rebase_spellcheck_cache_after_edit` |
| 5759–5783 | 25 | `platform_edit_applied` |
| 5804–5821 | 18 | `sync_reveal_to_active_cursor` |
| 5823–5843 | 21 | `queue_active_caret_reveal_after_layout` |

</details>

_Showing 40 of 361 — raise `--max-rows` for the rest._

<a id="f15-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 673–673 | use | `landing::LandingWindow` | — | — |
| 892–892 | use | `settings::SettingsWindow` | — | — |
| 2068–2460 | struct | `WorkspaceWindow` | `struct WorkspaceWindow` | — |
| 2480–2875 | method | `new` | `pub fn new(init: WorkspaceInit, app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 26526–26526 | pub(crate) | mod | `text_utf16` | — |

<a id="f15-imports"></a>

### Imports

28 `use` declaration(s) expanding to 370 imported path(s), from 27 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `async_channel` | external | 2 | 83–83 |
| `caption` | external | 1 | 305–305 |
| `chrome_helpers` | external | 1 | 366–366 |
| `crate` | internal | 158 | 1–4 |
| `editor_page_math` | external | 1 | 619–619 |
| `editor_pointer` | external | 1 | 26524–26524 |
| `editor_render` | external | 1 | 25510–25510 |
| `editor_scroll` | external | 1 | 26540–26540 |
| `editor_shaping` | external | 1 | 1314–1314 |
| `external_flat` | external | 1 | 653–653 |
| `find_helpers` | external | 1 | 26521–26521 |
| `fmt` | external | 1 | 650–650 |
| `gpui` | external | 58 | 84–84 |
| `inkvault_core` | external | 105 | 94–94 |
| `inkvault_search_index` | external | 12 | 137–137 |
| `landing` | external | 1 | 673–673 |
| `lifecycle_helpers` | external | 1 | 26587–26587 |
| `read_aloud_helpers` | external | 1 | 26546–26546 |
| `rename_helpers` | external | 1 | 26530–26530 |
| `search_helpers` | external | 1 | 616–616 |
| `settings` | external | 1 | 892–892 |
| `std` | std | 14 | 142–142 |
| `table_layout` | external | 1 | 25507–25507 |
| `text_measure` | external | 1 | 670–670 |
| `text_utf16` | external | 1 | 26527–26527 |
| `ui_scale` | external | 1 | 26543–26543 |
| `vault_paths` | external | 1 | 26590–26590 |

<details><summary>Every imported path</summary>

**`async_channel`** — external

- L83 — `async_channel::Receiver`
- L83 — `async_channel::Sender`

**`caption`** — external

- L305 — `caption::*`

**`chrome_helpers`** — external

- L366 — `chrome_helpers::*`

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

- L619 — `editor_page_math::*`

**`editor_pointer`** — external

- L26524 — `editor_pointer::*`

**`editor_render`** — external

- L25510 — `editor_render::*`

**`editor_scroll`** — external

- L26540 — `editor_scroll::*`

**`editor_shaping`** — external

- L1314 — `editor_shaping::*`

**`external_flat`** — external

- L653 — `external_flat::*`

**`find_helpers`** — external

- L26521 — `find_helpers::*`

**`fmt`** — external

- L650 — `fmt::*`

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

- L673 — `landing::LandingWindow`

**`lifecycle_helpers`** — external

- L26587 — `lifecycle_helpers::*`

**`read_aloud_helpers`** — external

- L26546 — `read_aloud_helpers::*`

**`rename_helpers`** — external

- L26530 — `rename_helpers::*`

**`search_helpers`** — external

- L616 — `search_helpers::*`

**`settings`** — external

- L892 — `settings::SettingsWindow`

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

- L25507 — `table_layout::*`

**`text_measure`** — external

- L670 — `text_measure::*`

**`text_utf16`** — external

- L26527 — `text_utf16::*`

**`ui_scale`** — external

- L26543 — `ui_scale::*`

**`vault_paths`** — external

- L26590 — `vault_paths::*`

</details>

<a id="f15-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

3 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 3 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 6711 | `unreachable!` | production | `impl WorkspaceWindow::spawn_file_operation` |
| 8457 | `unreachable!` | production | `impl WorkspaceWindow::execute_spotlight_command` |
| 8692 | `unreachable!` | production | `impl WorkspaceWindow::maybe_dispatch_search` |

<a id="f15-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 874 | 3.3% |
| Comment | 3498 | 13.2% |
| Code | 22227 | 83.6% |
| Total | 26599 | 100% |

- Inside a top-level item (attributes and doc comments included): **26415** (99.3%)
- Outside every top-level item: **184** — 155 blank, 29 comment, 0 code

**`//` comments directly above an item** — 7 block(s). Only `///` becomes a doc
attribute, so the AST does not see these and a tool that moves the item will leave them
behind. They are the item's de-facto doc comment.

| Lines | Above | Comment |
|---|---|---|
| 158–161 | `CARET_REVEAL_PRECISE_FRAMES` | // Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll. |
| 169–173 | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | // How often the managed Temporary-files workspace re-checks that its mirrors and their external |
| 175–178 | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | // The floor for the same check when it is triggered by the window becoming active. Activation is the |
| 183–188 | `SIDEBAR_RESIZE_GRAB_WIDTH` | // The sidebar's resize grab band. The visible affordance is the 1px sidebar border, but a 1px hit |
| 384–387 | `EDITOR_DRAG_AUTOSCROLL_BAND` | // Drag-selection edge autoscroll. The band is measured inward from the editor viewport edge: a |
| 391–393 | `EDITOR_LIST_OVERDRAW_PX` | // Roughly three editor rows on either side absorb wheel bursts without shaping an extra |
| 395–397 | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | // Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row |

<a id="f15-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 553 methods over 22472 lines (84.5% of the file) at 2479–24950. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 26599 lines, 279 top-level items, 881 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl Render for EditorSurface::render` is 764 lines** (25513–26276) with 31 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_settings_content` is 732 lines** (23166–23897) with 17 branches. Long and branchy: the body is doing several jobs at once.

5. **`impl WorkspaceWindow::render_context_menu` is 670 lines** (24111–24780) with 35 branches. Long and branchy: the body is doing several jobs at once.

6. **`impl WorkspaceWindow::render_tree` is 523 lines** (16379–16901) with 28 branches. Long and branchy: the body is doing several jobs at once.

7. **`impl WorkspaceWindow::render_flat_files` is 495 lines** (16903–17397) with 18 branches. Long and branchy: the body is doing several jobs at once.

8. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

9. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f15-docs)

10. **`show_notice` is called from 38 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

11. **`impl WorkspaceWindow::render_tree` nests 11 deep** (16379–16901). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

12. **`impl WorkspaceWindow::render_flat_files` nests 10 deep** (16903–17397). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

13. **`impl WorkspaceWindow::render_tabbar` nests 10 deep** (19917–20141). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

14. **`impl WorkspaceWindow::apply_event` has 58 branches** (3501–3955). The number of paths through it is what a test has to cover.

15. **`impl WorkspaceWindow::on_key_down` has 53 branches** (5399–5710). The number of paths through it is what a test has to cover.

16. **`impl WorkspaceWindow::tick` has 44 branches** (2877–3196). The number of paths through it is what a test has to cover.

17. **7 name(s) are defined more than once in this file.** Every call-graph edge to them is ambiguous; they are also the first thing a reader stumbles on when searching for a name.

18. **Fewer than half of the documentable items are documented** (274 / 853). In a file this size the doc comment is the only thing that survives a move.

19. **33 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

20. **13 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

21. **3 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f15-index"></a>

### Index A–Z

Every item, alphabetically. 881 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | const | 260–260 | 1 | — | — |
| `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | const | 349–349 | 1 | — | — |
| `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | const | 351–356 | 6 | — | — |
| `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | const | 261–267 | 7 | — | — |
| `AUTOSAVE_DELAY` | const | 154–154 | 1 | — | — |
| `ActivityRailDragState` | struct | 968–973 | 6 | — | — |
| `ActivityRailItem` | struct | 962–966 | 5 | — | — |
| `ActivityRailPluginEntry` | type alias | 358–363 | 6 | — | — |
| `ActivityRailSection` | enum | 956–960 | 5 | — | — |
| `BASE_REM_SIZE` | const | 451–451 | 1 | — | — |
| `CARET_BLINK` | const | 157–157 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAME` | const | 164–164 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAMES` | const | 163–163 | 1 | — | — |
| `CARET_REVEAL_PRECISE_FRAMES` | const | 162–162 | 1 | — | — |
| `CODE_COPY_CONFIRMATION_TTL` | const | 2041–2042 | 2 | — | — |
| `CODE_COPY_CONTROL_MIN_WIDTH` | const | 2044–2049 | 6 | — | — |
| `CONTEXT_MENU_SPELLING_ROWS` | const | 780–784 | 5 | — | — |
| `CONTEXT_MENU_SPELLING_ROW_IDS` | const | 786–794 | 9 | — | — |
| `CodeCopyConfirmation` | struct | 2028–2039 | 12 | — | — |
| `ContextMenuSpelling` | struct | 763–778 | 16 | — | — |
| `ContextMenuState` | struct | 755–761 | 7 | — | — |
| `ContextMenuTarget` | enum | 744–753 | 10 | — | — |
| `ControlTooltip` | struct | 1868–1870 | 3 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_BAND` | const | 388–388 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | const | 389–389 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_TICK` | const | 390–390 | 1 | — | — |
| `EDITOR_FONT_SIZE_MAX` | const | 458–458 | 1 | — | — |
| `EDITOR_FONT_SIZE_MIN` | const | 455–457 | 3 | — | — |
| `EDITOR_FONT_SIZE_STEP` | const | 453–454 | 2 | — | — |
| `EDITOR_LIST_OVERDRAW_PX` | const | 394–394 | 1 | — | — |
| `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | const | 400–400 | 1 | — | — |
| `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | const | 398–398 | 1 | — | — |
| `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | const | 383–383 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAME` | const | 432–432 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAMES` | const | 422–431 | 10 | — | — |
| `EDITOR_SHAPED_LINE_CACHE_LIMIT` | const | 399–399 | 1 | — | — |
| `EDITOR_TABLE_METRICS_CACHE_LIMIT` | const | 401–403 | 3 | — | — |
| `EDITOR_TOOLBAR_CONTROL_GAP` | const | 279–279 | 1 | — | — |
| `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | const | 268–268 | 1 | — | — |
| `EVENT_PUMP` | const | 153–153 | 1 | — | — |
| `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | const | 179–179 | 1 | — | — |
| `EXTERNAL_EXISTENCE_POLL_INTERVAL` | const | 174–174 | 1 | — | — |
| `EditorBlockLayout` | struct | 1294–1305 | 12 | — | — |
| `EditorDragAutoscroll` | struct | 1342–1353 | 12 | — | — |
| `EditorFontMetricsCache` | struct | 1407–1413 | 7 | — | — |
| `EditorNumberShapeCache` | struct | 1466–1471 | 6 | — | — |
| `EditorNumberShapeCacheEntry` | struct | 1461–1464 | 4 | — | — |
| `EditorNumberShapeKey` | struct | 1454–1459 | 6 | — | — |
| `EditorPageTurn` | enum | 2009–2026 | 18 | — | — |
| `EditorPointerCellLayout` | struct | 1333–1340 | 8 | — | — |
| `EditorPointerRowLayout` | struct | 1316–1331 | 16 | — | — |
| `EditorPositionAuthority` | enum | 26562–26584 | 23 | — | — |
| `EditorPreparedBlockCache` | struct | 1429–1434 | 6 | — | — |
| `EditorPreparedBlockCacheEntry` | struct | 1424–1427 | 4 | — | — |
| `EditorPreparedBlockKey` | struct | 1415–1422 | 8 | — | — |
| `EditorScrollRequest` | struct | 1973–2007 | 35 | — | — |
| `EditorScrollbarFrameUnits` | struct | 26548–26560 | 13 | — | — |
| `EditorShapedLineCache` | struct | 1447–1452 | 6 | — | — |
| `EditorShapedLineCacheEntry` | struct | 1442–1445 | 4 | — | — |
| `EditorShapedLineKey` | struct | 1436–1440 | 5 | — | — |
| `EditorShapedLineLayout` | struct | 1042–1047 | 6 | — | — |
| `EditorSurface` | struct | 1751–1763 | 13 | — | — |
| `EditorTableMetrics` | struct | 1473–1478 | 6 | — | — |
| `EditorTableMetricsCache` | struct | 1486–1496 | 11 | — | — |
| `EditorTableMetricsEntry` | struct | 1480–1484 | 5 | — | — |
| `EditorTextLayout` | enum | 1049–1053 | 5 | — | — |
| `EditorTypographySignature` | struct | 1742–1749 | 8 | — | — |
| `ExpectedSelfRename` | struct | 695–700 | 6 | — | — |
| `ExternalClosePrompt` | struct | 1036–1040 | 5 | — | — |
| `FIND_BAR_ACTION_WIDTH` | const | 504–508 | 5 | — | — |
| `FIND_BAR_ALL_WIDTH` | const | 535–540 | 6 | — | — |
| `FIND_BAR_COLUMNS` | const | 511–533 | 23 | — | — |
| `FIND_BAR_CONTROL_SIZE` | const | 485–489 | 5 | — | — |
| `FIND_BAR_EDGE_INSET` | const | 475–476 | 2 | — | — |
| `FIND_BAR_FIELD_COLUMN` | const | 509–510 | 2 | — | — |
| `FIND_BAR_GAP` | const | 499–500 | 2 | — | — |
| `FIND_BAR_MIN_WIDTH` | const | 470–474 | 5 | — | — |
| `FIND_BAR_OPTIONS_WIDTH` | const | 492–498 | 7 | — | — |
| `FIND_BAR_OPTION_GAP` | const | 501–503 | 3 | — | — |
| `FIND_BAR_OPTION_SIZE` | const | 490–491 | 2 | — | — |
| `FIND_BAR_STANDARD_WIDTH` | const | 463–469 | 7 | — | — |
| `FIND_BAR_WIDEN_STRIP_WIDTH` | const | 477–484 | 8 | — | — |
| `FIND_COUNT_ALPHA` | const | 559–564 | 6 | — | — |
| `FIND_COUNT_EMPTY_ALPHA` | const | 565–565 | 1 | — | — |
| `FIND_COUNT_PENDING_LABEL` | const | 584–590 | 7 | — | — |
| `FIND_END_OF_MATCHES_NOTICE` | const | 577–582 | 6 | — | — |
| `FIND_EVENT_ALPHA` | const | 566–566 | 1 | — | — |
| `FIND_EVENT_FADE` | const | 552–557 | 6 | — | — |
| `FIND_EVENT_TTL` | const | 549–550 | 2 | — | — |
| `FIND_FIELD_FONT_BASE` | const | 459–461 | 3 | — | — |
| `FIND_MATCH_CORNER_RADIUS` | const | 601–606 | 6 | — | — |
| `FIND_MATCH_OUTLINE_WIDTH` | const | 596–600 | 5 | — | — |
| `FIND_NO_MORE_ABOVE` | const | 594–594 | 1 | — | — |
| `FIND_NO_MORE_BELOW` | const | 591–593 | 3 | — | — |
| `FIND_REGEX_METACHARACTERS` | const | 568–575 | 8 | — | — |
| `FIND_START_OF_MATCHES_NOTICE` | const | 583–583 | 1 | — | — |
| `FLAT_PREVIEW_CACHE_MAX` | const | 240–245 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_AHEAD` | const | 233–238 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_BACK` | const | 226–231 | 6 | — | — |
| `FLAT_ROW_PREVIEW_MAX_CHARS` | const | 217–224 | 8 | — | — |
| `FLAT_TWO_LINE_LINE_HEIGHT` | const | 247–248 | 2 | — | — |
| `FLAT_TWO_LINE_PREVIEW_SCALE` | const | 250–252 | 3 | — | — |
| `FileOperationKind` | enum | 984–1002 | 19 | — | — |
| `FileTooltipOverlay` | struct | 1894–1902 | 9 | — | — |
| `FileTooltipPlacement` | enum | 1888–1892 | 5 | — | — |
| `FileTooltipPreview` | struct | 1904–1913 | 10 | — | — |
| `FlatPreviewEntry` | struct | 655–667 | 13 | — | — |
| `FontSettingTarget` | enum | 872–878 | 7 | — | — |
| `GIT_CHANGES_REFRESH_INTERVAL` | const | 412–412 | 1 | — | — |
| `GIT_HISTORY_LIMIT` | const | 413–413 | 1 | — | — |
| `GIT_HISTORY_POPUP_GAP` | const | 382–382 | 1 | — | — |
| `GIT_STATUS_DELAY` | const | 411–411 | 1 | — | — |
| `GitRenameInFlight` | struct | 736–742 | 7 | — | — |
| `INDEX_HEALTH_RECHECK_DELAY` | const | 168–168 | 1 | — | — |
| `INLINE_TITLE_BOTTOM_PADDING` | const | 256–258 | 3 | — | — |
| `INLINE_TITLE_FONT_SCALE` | const | 254–254 | 1 | — | — |
| `INLINE_TITLE_ROW_HEIGHT` | const | 255–255 | 1 | — | — |
| `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | const | 166–166 | 1 | — | — |
| `LinkDestination` | enum | 2462–2471 | 10 | — | — |
| `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | const | 335–348 | 14 | — | — |
| `MINIMAP_AUTO_LINE_THRESHOLD` | const | 416–416 | 1 | — | — |
| `MINIMAP_DRAG_THRESHOLD_PX` | const | 419–419 | 1 | — | — |
| `MINIMAP_RETRY_DELAY` | const | 415–415 | 1 | — | — |
| `MINIMAP_UPDATE_DELAY` | const | 414–414 | 1 | — | — |
| `MINIMAP_WHEEL_LINE_PX` | const | 417–417 | 1 | — | — |
| `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | const | 418–418 | 1 | — | — |
| `MinimapPointerGesture` | struct | 926–933 | 8 | — | — |
| `NORMAL_TOPBAR_HEIGHT` | const | 280–287 | 8 | — | — |
| `NavigationDisposition` | enum | 813–817 | 5 | — | — |
| `PAGE_SCROLL_HISTORY_LIMIT` | const | 448–450 | 3 | — | — |
| `PAGE_SCROLL_OVERLAP_LINES` | const | 433–447 | 15 | — | — |
| `PendingEditorBlockLayout` | struct | 1355–1367 | 13 | — | — |
| `PendingFileOperation` | struct | 1024–1028 | 5 | — | — |
| `PendingGitRenameDecision` | struct | 723–734 | 12 | — | — |
| `PendingReadAloudDocumentChange` | struct | 1965–1971 | 7 | — | — |
| `PendingRenamePreview` | struct | 702–721 | 20 | — | — |
| `PendingSpellSuggestion` | struct | 796–800 | 5 | — | — |
| `PendingTransformPreview` | struct | 1381–1387 | 7 | — | — |
| `PendingTtsAction` | enum | 1956–1963 | 8 | — | — |
| `PendingTtsConsent` | struct | 1950–1954 | 5 | — | — |
| `PendingVaultSwitch` | struct | 1030–1034 | 5 | — | — |
| `PluginCommandChoice` | struct | 1389–1393 | 5 | — | — |
| `PluginCommandPicker` | struct | 1395–1405 | 11 | — | — |
| `QueuedTtsRender` | struct | 1943–1948 | 6 | — | — |
| `RAIL_BUTTON_SIZE` | const | 316–321 | 6 | — | — |
| `RAIL_HORIZONTAL_PADDING` | const | 324–324 | 1 | — | — |
| `RAIL_ICON_SIZE` | const | 322–322 | 1 | — | — |
| `RAIL_ITEM_GAP` | const | 323–323 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_ALPHA` | const | 333–333 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_HEIGHT` | const | 332–332 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_WIDTH` | const | 326–331 | 6 | — | — |
| `RenameEdit` | struct | 682–693 | 12 | — | — |
| `RenameSurface` | enum | 675–680 | 6 | — | — |
| `RenameWordClass` | enum | 26532–26537 | 6 | — | — |
| `ReplaceUndoReveal` | struct | 2051–2066 | 16 | — | — |
| `SCROLLBAR_INSET` | const | 180–180 | 1 | — | — |
| `SCROLLBAR_MIN_THUMB` | const | 182–182 | 1 | — | — |
| `SCROLLBAR_WIDTH` | const | 181–181 | 1 | — | — |
| `SCROLL_TO_TOP_FRAME` | const | 421–421 | 1 | — | — |
| `SCROLL_TO_TOP_FRAMES` | const | 420–420 | 1 | — | — |
| `SEARCH_DELAY` | const | 155–155 | 1 | — | — |
| `SEARCH_MIN_INDEXED_QUERY_CHARS` | const | 375–381 | 7 | — | — |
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
| `SPINNER_GLYPH_STEP` | const | 621–627 | 7 | — | — |
| `SPOTLIGHT_CONTENT_DELAY` | const | 156–156 | 1 | — | — |
| `STATUS_BAR_HEIGHT` | const | 309–314 | 6 | — | — |
| `ScrollbarDrag` | struct | 920–924 | 5 | — | — |
| `ScrollbarKind` | enum | 910–918 | 9 | — | — |
| `SettingsSection` | enum | 819–829 | 11 | — | — |
| `SidebarFileView` | enum | 935–939 | 5 | — | — |
| `SidebarFilterState` | type alias | 975–982 | 8 | — | — |
| `SidebarPanelMode` | enum | 941–946 | 6 | — | — |
| `SpellSuggestionMenu` | struct | 802–811 | 10 | — | — |
| `TABBAR_HEIGHT` | const | 307–307 | 1 | — | — |
| `TABLE_CELL_PADDING_X` | const | 404–405 | 2 | — | — |
| `TABLE_CELL_RULE_WIDTH` | const | 406–407 | 2 | — | — |
| `TABLE_ROW_EDGE_WIDTH` | const | 408–409 | 2 | — | — |
| `TAB_LABEL_TINT_ALPHA` | const | 639–646 | 8 | — | — |
| `TAB_LABEL_TINT_ALPHA_ACTIVE` | const | 647–647 | 1 | — | — |
| `TOOLTIP_PREVIEW_LINE_CHARS` | const | 608–613 | 6 | — | — |
| `TOPBAR_CONTROL_HEIGHT` | const | 277–277 | 1 | — | — |
| `TOPBAR_CONTROL_WIDTH` | const | 269–276 | 8 | — | — |
| `TOPBAR_ICON_SIZE` | const | 278–278 | 1 | — | — |
| `TOP_CHROME_COLLAPSED_WIDTH` | const | 368–373 | 6 | — | — |
| `TRANSFORM_PREVIEW_OVERDRAW_PX` | const | 410–410 | 1 | — | — |
| `TREE_DRAG_THRESHOLD_PX` | const | 259–259 | 1 | — | — |
| `TREE_LABEL_OPTIONS` | const | 629–637 | 9 | — | — |
| `TreeDragState` | struct | 948–954 | 7 | — | — |
| `TreeProjectionCache` | struct | 1859–1866 | 8 | — | — |
| `TtsRenderQueueTooltip` | struct | 1915–1917 | 3 | — | — |
| `UI_ZOOM_STEP` | const | 452–452 | 1 | — | — |
| `WINDOWS_CAPTION_BUTTON_WIDTH` | const | 288–295 | 8 | — | — |
| `WINDOWS_FLOATING_CAPTION_HEIGHT` | const | 296–302 | 7 | — | — |
| `WorkspaceWindow` | struct | 2068–2460 | 393 | pub | — |
| `_` | const | 542–547 | 6 | — | — |
| `accept_search_suggestion` | method | 7964–7978 | 15 | — | `impl WorkspaceWindow` |
| `activate_global_search` | method | 14248–14271 | 24 | — | `impl WorkspaceWindow` |
| `activate_outline_heading` | method | 18267–18304 | 38 | — | `impl WorkspaceWindow` |
| `activate_search_result_row` | method | 19185–19204 | 20 | — | `impl WorkspaceWindow` |
| `activate_search_selection` | method | 8474–8586 | 113 | — | `impl WorkspaceWindow` |
| `activate_tab_flow` | method | 4845–4876 | 32 | — | `impl WorkspaceWindow` |
| `active_caret_is_far_offscreen` | method | 5854–5893 | 40 | — | `impl WorkspaceWindow` |
| `active_caret_popup_anchor` | method | 9101–9115 | 15 | — | `impl WorkspaceWindow` |
| `active_document_file_name` | method | 3491–3499 | 9 | — | `impl WorkspaceWindow` |
| `active_filter_target` | method | 7320–7329 | 10 | — | `impl WorkspaceWindow` |
| `activity_rail_insertion_line_for` | method | 17438–17442 | 5 | — | `impl WorkspaceWindow` |
| `adjust_font_size` | method | 22843–22861 | 19 | — | `impl WorkspaceWindow` |
| `advance_pending_file_operation` | method | 6609–6623 | 15 | — | `impl WorkspaceWindow` |
| `advance_pending_vault_switch` | method | 12300–12314 | 15 | — | `impl WorkspaceWindow` |
| `animate_editor_scroll_to_progress` | method | 14044–14101 | 58 | — | `impl WorkspaceWindow` |
| `animate_far_offscreen_enter_to_caret` | method | 5895–5939 | 45 | — | `impl WorkspaceWindow` |
| `apply_context_menu_spelling` | method | 9313–9334 | 22 | — | `impl WorkspaceWindow` |
| `apply_deferred_session_dirty` | method | 15761–15776 | 16 | — | `impl WorkspaceWindow` |
| `apply_editor_font_preset` | method | 22880–22890 | 11 | — | `impl WorkspaceWindow` |
| `apply_event` | method | 3501–3955 | 455 | — | `impl WorkspaceWindow` |
| `apply_find_replacement` | method | 9686–9788 | 103 | — | `impl WorkspaceWindow` |
| `apply_find_result` | method | 9977–10039 | 63 | — | `impl WorkspaceWindow` |
| `apply_markdown_code_block` | method | 14504–14531 | 28 | — | `impl WorkspaceWindow` |
| `apply_markdown_heading` | method | 14480–14502 | 23 | — | `impl WorkspaceWindow` |
| `apply_markdown_separator` | method | 14453–14478 | 26 | — | `impl WorkspaceWindow` |
| `apply_markdown_wrap` | method | 14429–14451 | 23 | — | `impl WorkspaceWindow` |
| `apply_minimap_result` | method | 10560–10582 | 23 | — | `impl WorkspaceWindow` |
| `apply_pending_search_jump` | method | 8588–8637 | 50 | — | `impl WorkspaceWindow` |
| `apply_reconciled_vault` | method | 3957–4029 | 73 | — | `impl WorkspaceWindow` |
| `apply_save_result` | method | 11927–12205 | 279 | — | `impl WorkspaceWindow` |
| `apply_scrollbar_progress` | method | 13968–14042 | 75 | — | `impl WorkspaceWindow` |
| `apply_search_highlight_result` | method | 8957–8984 | 28 | — | `impl WorkspaceWindow` |
| `apply_search_input_history` | method | 7690–7700 | 11 | — | `impl WorkspaceWindow` |
| `apply_search_result` | method | 8770–8908 | 139 | — | `impl WorkspaceWindow` |
| `apply_selected_spell_suggestion` | method | 9293–9311 | 19 | — | `impl WorkspaceWindow` |
| `apply_spell_popup_result` | method | 9237–9291 | 55 | — | `impl WorkspaceWindow` |
| `apply_spell_suggestion_result` | method | 9228–9235 | 8 | — | `impl WorkspaceWindow` |
| `apply_spellcheck_result` | method | 9058–9099 | 42 | — | `impl WorkspaceWindow` |
| `arm_pending_rename_preview` | method | 6637–6656 | 20 | — | `impl WorkspaceWindow` |
| `arm_scrollbar_drag` | method | 13937–13966 | 30 | — | `impl WorkspaceWindow` |
| `async_channel::{Receiver, Sender}` | use | 83–83 | 1 | — | `async_channel` |
| `attach_file_tooltip_preview` | method | 13016–13037 | 22 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 17444–17450 | 7 | — | `impl WorkspaceWindow` |
| `begin_editor_click_selection` | method | 5218–5255 | 38 | — | `impl WorkspaceWindow` |
| `begin_editor_selection` | method | 5177–5216 | 40 | — | `impl WorkspaceWindow` |
| `begin_external_remove_export` | method | 16271–16281 | 11 | — | `impl WorkspaceWindow` |
| `begin_file_operation` | method | 6534–6607 | 74 | — | `impl WorkspaceWindow` |
| `begin_file_tooltip` | method | 12970–13014 | 45 | — | `impl WorkspaceWindow` |
| `begin_filter_pointer` | method | 7416–7457 | 42 | — | `impl WorkspaceWindow` |
| `begin_find_field_pointer` | method | 20927–20956 | 30 | — | `impl WorkspaceWindow` |
| `begin_minimap_gesture` | method | 11680–11734 | 55 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6773–6786 | 14 | — | `impl WorkspaceWindow` |
| `begin_open_vault` | method | 12404–12417 | 14 | — | `impl WorkspaceWindow` |
| `begin_rename_on` | method | 6159–6198 | 40 | — | `impl WorkspaceWindow` |
| `begin_rename_selected` | method | 6141–6157 | 17 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 13404–13412 | 9 | — | `impl WorkspaceWindow` |
| `begin_scrollbar_drag` | method | 13881–13903 | 23 | — | `impl WorkspaceWindow` |
| `begin_search_input_pointer` | method | 7215–7256 | 42 | — | `impl WorkspaceWindow` |
| `begin_search_result_tooltip` | method | 13056–13104 | 49 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 13304–13307 | 4 | — | `impl WorkspaceWindow` |
| `begin_trash` | method | 6828–6849 | 22 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 12656–12668 | 13 | — | `impl WorkspaceWindow` |
| `block` | method | 1308–1310 | 3 | — | `impl EditorBlockLayout` |
| `bounds` | method | 1070–1077 | 8 | — | `impl EditorTextLayout` |
| `bounds_for_range` | method | 25336–25432 | 97 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `cancel_editor_scroll_tween` | method | 10993–11004 | 12 | — | `impl WorkspaceWindow` |
| `cancel_external_close_prompt` | method | 16213–16222 | 10 | — | `impl WorkspaceWindow` |
| `cancel_pending_caret_reveal` | method | 5845–5852 | 8 | — | `impl WorkspaceWindow` |
| `cancel_pending_file_operation_for` | method | 6625–6635 | 11 | — | `impl WorkspaceWindow` |
| `cancel_pending_vault_switch_for` | method | 12316–12326 | 11 | — | `impl WorkspaceWindow` |
| `caption` | mod | 304–304 | 1 | — | — |
| `caption::*` | use | 305–305 | 1 | — | `caption` |
| `capture_active_view_state` | method | 4918–4949 | 32 | — | `impl WorkspaceWindow` |
| `capture_edit_scroll_anchor` | method | 5785–5802 | 18 | — | `impl WorkspaceWindow` |
| `capture_live_view_state_if_changed` | method | 4951–5004 | 54 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_if_changed` | method | 16072–16084 | 13 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_model` | method | 16025–16070 | 46 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 9630–9635 | 6 | — | `impl WorkspaceWindow` |
| `caret_position_for_index` | method | 1116–1131 | 16 | — | `impl EditorTextLayout` |
| `centre_editor_list_on_top` | method | 10903–10917 | 15 | — | `impl WorkspaceWindow` |
| `centre_outline_row` | method | 18085–18102 | 18 | — | `impl WorkspaceWindow` |
| `centred_scroll_row_offset` | method | 10876–10901 | 26 | — | `impl WorkspaceWindow` |
| `character_index_for_point` | method | 25434–25497 | 64 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `chrome_helpers` | mod | 365–365 | 1 | — | — |
| `chrome_helpers::*` | use | 366–366 | 1 | — | `chrome_helpers` |
| `clear_filter` | method | 7518–7525 | 8 | — | `impl WorkspaceWindow` |
| `clear_find_results` | method | 10065–10078 | 14 | — | `impl WorkspaceWindow` |
| `clear_search_highlights` | method | 9412–9421 | 10 | — | `impl WorkspaceWindow` |
| `clear_spellcheck_pass` | method | 8986–8994 | 9 | — | `impl WorkspaceWindow` |
| `close_find_in_file` | method | 9455–9465 | 11 | — | `impl WorkspaceWindow` |
| `close_pending_tabs_for_document` | method | 15121–15142 | 22 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 13296–13302 | 7 | — | `impl WorkspaceWindow` |
| `close_spotlight` | method | 7916–7935 | 20 | — | `impl WorkspaceWindow` |
| `close_tab` | method | 15381–15409 | 29 | — | `impl WorkspaceWindow` |
| `close_vault_switcher` | method | 13234–13243 | 10 | — | `impl WorkspaceWindow` |
| `collapse_tree_button` | method | 18460–18522 | 63 | — | `impl WorkspaceWindow` |
| `commit_rename` | method | 6438–6532 | 95 | — | `impl WorkspaceWindow` |
| `compact_lru_if_needed` | method | 1578–1584 | 7 | — | `impl EditorPreparedBlockCache` |
| `compact_lru_if_needed` | method | 1647–1653 | 7 | — | `impl EditorShapedLineCache` |
| `compact_lru_if_needed` | method | 1716–1722 | 7 | — | `impl EditorNumberShapeCache` |
| `confirm_code_copy` | method | 3210–3243 | 34 | — | `impl WorkspaceWindow` |
| `confirm_external_close_save` | method | 16283–16377 | 95 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 15191–15199 | 9 | — | `impl WorkspaceWindow` |
| `copy_editor_selection` | method | 14583–14600 | 18 | — | `impl WorkspaceWindow` |
| `copy_filter_selection` | method | 7578–7584 | 7 | — | `impl WorkspaceWindow` |
| `copy_find_selection` | method | 9861–9868 | 8 | — | `impl WorkspaceWindow` |
| `copy_rename_selection` | method | 6324–6333 | 10 | — | `impl WorkspaceWindow` |
| `copy_search_input_selection` | method | 14691–14697 | 7 | — | `impl WorkspaceWindow` |
| `copy_vault_switcher_selection` | method | 14643–14649 | 7 | — | `impl WorkspaceWindow` |
| `crate::platform::media_session::{MediaSession, MediaSession…` | use | 1–3 | 3 | — | `crate::platform::media_session` |
| `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceIn…` | use | 4–82 | 79 | — | `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit}, commands::*, find_in_file::{FindRequest, FindResult, FindWorker, replacement_edits}, font_catalog::{FontCatalogWorker, with_recommended_fonts}, git::{GitRepoState, GitRequest, GitResult, GitWorker}, inline_image::{InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState, InlineImageWorker, supported_data_image_target}, minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker}, models::{ActiveGitFileStatus, AppModel, EditScrollAnchor, EditorViewState, FindBarWidth, FindField, FindOptions, FindRevealAnchor, FindState, GitUiState, HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind, SearchState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height}, platform::paths::{move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options}, plugins::{PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker, TransformInvocation, TransformPlan, read_aloud::{BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD, READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker, RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest, SpeechBackend}, tts_host::{self, PluginTtsBackend}}, render_telemetry::{self, Counter, Stage}, rich_clipboard, search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker}, spellcheck::{SpellSuggestionRequest, SpellSuggestionResult, SpellcheckRequest, SpellcheckResult, SpellcheckWorker}, spotlight::{commands::{SpotlightCommandAction, SpotlightCommandMatch}, frecency, model::{SpotlightItem, SpotlightScope, SpotlightScopeKind}}, theme, ui::{conflict_banner::CONFLICT_COPY, editor::{EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM, EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS, EDITOR_TOP_PADDING, readable_content_width}, editor_block, file_tree::{VisibleTreeRow, flat_files_with_manual_order, matching_rows_with_manual_order, move_manual_path_before, ordered_flat_file_paths, ordered_paths, visible_rows_with_manual_order}, filter_field::{FilterField, FilterTarget}, icons, quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH}, right_pane::{self, RightPaneContent}, search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, search_preview_excerpt, single_line_snippet, snippet_highlights}, shell::{ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, BG_EDITOR, BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG, ERROR, ICON, ICON_MUTED, LINK, READ_ALOUD_LINE_BG, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SEARCH_MATCH_OUTLINE, SUCCESS, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING}, sidebar::{FLAT_TWO_LINE_ROW_HEIGHT, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT}, status_bar::save_label, tab_bar` |
| `current_editor_top_source_line` | method | 11838–11851 | 14 | — | `impl WorkspaceWindow` |
| `current_search_len` | method | 7887–7893 | 7 | — | `impl WorkspaceWindow` |
| `cut_editor_selection` | method | 14602–14630 | 29 | — | `impl WorkspaceWindow` |
| `cut_filter_selection` | method | 7586–7593 | 8 | — | `impl WorkspaceWindow` |
| `cut_find_selection` | method | 9870–9882 | 13 | — | `impl WorkspaceWindow` |
| `cut_rename_selection` | method | 6335–6345 | 11 | — | `impl WorkspaceWindow` |
| `cut_search_input_selection` | method | 14699–14705 | 7 | — | `impl WorkspaceWindow` |
| `cut_vault_switcher_selection` | method | 14651–14661 | 11 | — | `impl WorkspaceWindow` |
| `cycle_tab` | method | 15159–15173 | 15 | — | `impl WorkspaceWindow` |
| `default_rename_stem` | method | 6368–6404 | 37 | — | `impl WorkspaceWindow` |
| `delete_filter_text` | method | 7510–7516 | 7 | — | `impl WorkspaceWindow` |
| `delete_search_input_text` | method | 7755–7773 | 19 | — | `impl WorkspaceWindow` |
| `detach_removed_external_document` | method | 16111–16147 | 37 | — | `impl WorkspaceWindow` |
| `disable_sidebar_follow_for_manual_scroll` | method | 15732–15759 | 28 | — | `impl WorkspaceWindow` |
| `discard_external_close_prompt` | method | 16224–16246 | 23 | — | `impl WorkspaceWindow` |
| `display_name_for_path` | method | 8112–8116 | 5 | — | `impl WorkspaceWindow` |
| `display_name_for_search_path` | method | 8131–8136 | 6 | — | `impl WorkspaceWindow` |
| `display_path_item_detail` | method | 8138–8148 | 11 | — | `impl WorkspaceWindow` |
| `document_id_for_relative_path` | method | 16086–16093 | 8 | — | `impl WorkspaceWindow` |
| `document_language_for_path` | method | 8118–8129 | 12 | — | `impl WorkspaceWindow` |
| `drain_media_session_events` | method | 3392–3430 | 39 | — | `impl WorkspaceWindow` |
| `drain_open_requests` | method | 3261–3288 | 28 | — | `impl WorkspaceWindow` |
| `drop` | method | 24953–24980 | 28 | — | `impl Drop for WorkspaceWindow` |
| `edit_history` | method | 14888–14938 | 51 | — | `impl WorkspaceWindow` |
| `editor_accepts_platform_input` | method | 5712–5730 | 19 | — | `impl WorkspaceWindow` |
| `editor_block_for_offset` | method | 10963–10984 | 22 | — | `impl WorkspaceWindow` |
| `editor_block_line_height` | method | 13458–13470 | 13 | — | `impl WorkspaceWindow` |
| `editor_block_line_metric` | method | 13472–13483 | 12 | — | `impl WorkspaceWindow` |
| `editor_drag_autoscroll_velocity` | method | 5286–5295 | 10 | — | `impl WorkspaceWindow` |
| `editor_focus_mode_active` | method | 20173–20177 | 5 | — | `impl WorkspaceWindow` |
| `editor_is_historical_preview` | method | 11798–11807 | 10 | — | `impl WorkspaceWindow` |
| `editor_is_read_only` | method | 10505–10516 | 12 | — | `impl WorkspaceWindow` |
| `editor_measured_row_height` | method | 11290–11311 | 22 | — | `impl WorkspaceWindow` |
| `editor_page_anchor_is_current` | method | 11496–11505 | 10 | — | `impl WorkspaceWindow` |
| `editor_page_base_line` | method | 11478–11494 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_controls_enabled` | method | 11603–11625 | 23 | — | `impl WorkspaceWindow` |
| `editor_page_down_target` | method | 11411–11437 | 27 | — | `impl WorkspaceWindow` |
| `editor_page_history_is_stale` | method | 11572–11582 | 11 | — | `impl WorkspaceWindow` |
| `editor_page_math` | mod | 618–618 | 1 | — | — |
| `editor_page_math::*` | use | 619–619 | 1 | — | `editor_page_math` |
| `editor_page_metric_row_height` | method | 11271–11288 | 18 | — | `impl WorkspaceWindow` |
| `editor_page_metric_target` | method | 11439–11476 | 38 | — | `impl WorkspaceWindow` |
| `editor_page_overlap_px` | method | 11313–11316 | 4 | — | `impl WorkspaceWindow` |
| `editor_page_path` | method | 11328–11358 | 31 | — | `impl WorkspaceWindow` |
| `editor_page_remembered_target` | method | 11507–11523 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_row_height` | method | 11253–11269 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_step_px` | method | 11318–11326 | 9 | — | `impl WorkspaceWindow` |
| `editor_page_target` | method | 11373–11409 | 37 | — | `impl WorkspaceWindow` |
| `editor_pointer` | mod | 26523–26523 | 1 | — | — |
| `editor_pointer::*` | use | 26524–26524 | 1 | — | `editor_pointer` |
| `editor_pointer_rows_are_current` | method | 11360–11371 | 12 | — | `impl WorkspaceWindow` |
| `editor_position_authority` | method | 13496–13503 | 8 | — | `impl WorkspaceWindow` |
| `editor_render` | mod | 25509–25509 | 1 | — | — |
| `editor_render::*` | use | 25510–25510 | 1 | — | `editor_render` |
| `editor_row_offset_in_block` | method | 10919–10961 | 43 | — | `impl WorkspaceWindow` |
| `editor_scroll` | mod | 26539–26539 | 1 | — | — |
| `editor_scroll::*` | use | 26540–26540 | 1 | — | `editor_scroll` |
| `editor_scroll_owned_by_hand` | method | 13485–13494 | 10 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_observed_units` | method | 13569–13648 | 80 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_row_height` | method | 13446–13456 | 11 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_target_offset` | method | 13650–13732 | 83 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_units` | method | 13505–13567 | 63 | — | `impl WorkspaceWindow` |
| `editor_shaping` | mod | 1313–1313 | 1 | — | — |
| `editor_shaping::*` | use | 1314–1314 | 1 | — | `editor_shaping` |
| `editor_source_line_is_on_screen` | method | 10225–10246 | 22 | — | `impl WorkspaceWindow` |
| `editor_text_metrics` | method | 1819–1856 | 38 | — | `impl EditorSurface` |
| `end_editor_selection` | method | 5281–5284 | 4 | — | `impl WorkspaceWindow` |
| `end_file_tooltip` | method | 13039–13054 | 16 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7483–7485 | 3 | — | `impl WorkspaceWindow` |
| `end_right_pane_resize` | method | 13436–13444 | 9 | — | `impl WorkspaceWindow` |
| `end_scrollbar_drag` | method | 14134–14145 | 12 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7289–7291 | 3 | — | `impl WorkspaceWindow` |
| `end_sidebar_resize` | method | 13335–13342 | 8 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible` | method | 5941–5951 | 11 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible_after_edit` | method | 5953–5961 | 9 | — | `impl WorkspaceWindow` |
| `ensure_manual_flat_file_order_seeded` | method | 12445–12465 | 21 | — | `impl WorkspaceWindow` |
| `ensure_manual_tree_order_seeded` | method | 12423–12443 | 21 | — | `impl WorkspaceWindow` |
| `ensure_note_loaded` | method | 4737–4772 | 36 | — | `impl WorkspaceWindow` |
| `enter_current_file_spotlight_scope` | method | 8393–8421 | 29 | — | `impl WorkspaceWindow` |
| `enter_sidebar_file_view` | method | 12875–12899 | 25 | — | `impl WorkspaceWindow` |
| `enter_spotlight_scope` | method | 8383–8391 | 9 | — | `impl WorkspaceWindow` |
| `execute_spotlight_command` | method | 8434–8472 | 39 | — | `impl WorkspaceWindow` |
| `expand_tree_ancestors_for_file` | method | 15683–15708 | 26 | — | `impl WorkspaceWindow` |
| `expected_search_index_files` | method | 4468–4505 | 38 | — | `impl WorkspaceWindow` |
| `extend_editor_selection` | method | 5257–5279 | 23 | — | `impl WorkspaceWindow` |
| `extend_editor_selection_to_pointer` | method | 5378–5397 | 20 | — | `impl WorkspaceWindow` |
| `external_display_name_for_path` | method | 8104–8110 | 7 | — | `impl WorkspaceWindow` |
| `external_entry_statuses` | method | 8031–8067 | 37 | — | `impl WorkspaceWindow` |
| `external_flat` | mod | 652–652 | 1 | — | — |
| `external_flat::*` | use | 653–653 | 1 | — | `external_flat` |
| `file_id_for_document` | method | 3340–3346 | 7 | — | `impl WorkspaceWindow` |
| `filter_accepts_platform_input` | method | 7331–7333 | 3 | — | `impl WorkspaceWindow` |
| `filter_bounds_for` | method | 7347–7350 | 4 | — | `impl WorkspaceWindow` |
| `filter_field` | method | 7305–7311 | 7 | — | `impl WorkspaceWindow` |
| `filter_field_mut` | method | 7313–7318 | 6 | — | `impl WorkspaceWindow` |
| `filter_utf16_for_point` | method | 7352–7386 | 35 | — | `impl WorkspaceWindow` |
| `find_accepts_platform_input` | method | 9790–9794 | 5 | — | `impl WorkspaceWindow` |
| `find_field_text` | method | 20883–20889 | 7 | — | `impl WorkspaceWindow` |
| `find_helpers` | mod | 26520–26520 | 1 | — | — |
| `find_helpers::*` | use | 26521–26521 | 1 | — | `find_helpers` |
| `find_input_byte_for_point` | method | 20891–20925 | 35 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live` | method | 9818–9828 | 11 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live_for` | method | 9796–9816 | 21 | — | `impl WorkspaceWindow` |
| `find_query_mutated` | method | 9467–9480 | 14 | — | `impl WorkspaceWindow` |
| `find_replacement_edits` | method | 9661–9684 | 24 | — | `impl WorkspaceWindow` |
| `finish_activity_rail_gesture` | method | 17470–17496 | 27 | — | `impl WorkspaceWindow` |
| `finish_ime_composition` | method | 5732–5739 | 8 | — | `impl WorkspaceWindow` |
| `finish_minimap_gesture` | method | 11782–11796 | 15 | — | `impl WorkspaceWindow` |
| `finish_move_destination` | method | 6788–6826 | 39 | — | `impl WorkspaceWindow` |
| `finish_scroll_editor_to_top` | method | 20560–20580 | 21 | — | `impl WorkspaceWindow` |
| `finish_tree_drag` | method | 12688–12788 | 101 | — | `impl WorkspaceWindow` |
| `flat_row_height` | method | 15891–15904 | 14 | — | `impl WorkspaceWindow` |
| `fmt` | mod | 649–649 | 1 | — | — |
| `fmt::*` | use | 650–650 | 1 | — | `fmt` |
| `focus_editor_body_start` | method | 6406–6436 | 31 | — | `impl WorkspaceWindow` |
| `focus_filter` | method | 7388–7403 | 16 | — | `impl WorkspaceWindow` |
| `focus_find_field` | method | 20867–20881 | 15 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 25501–25503 | 3 | — | `impl Focusable for WorkspaceWindow` |
| `font_family_for_target` | method | 22834–22841 | 8 | — | `impl WorkspaceWindow` |
| `formatting_targets_editor` | method | 14394–14402 | 9 | — | `impl WorkspaceWindow` |
| `from_preference` | method | 858–869 | 12 | — | `impl SettingsSection` |
| `get` | method | 1499–1511 | 13 | — | `impl EditorTableMetricsCache` |
| `get_or_insert_with` | method | 1538–1576 | 39 | — | `impl EditorPreparedBlockCache` |
| `get_or_insert_with` | method | 1610–1645 | 36 | — | `impl EditorShapedLineCache` |
| `get_or_insert_with` | method | 1679–1714 | 36 | — | `impl EditorNumberShapeCache` |
| `git` | mod | 2475–2475 | 1 | — | — |
| `gpui::{AnyElement, AnyWindowHandle, App, AppContext, Border…` | use | 84–93 | 10 | — | `gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyle, Bounds, ClipboardItem, Context, Corners, CursorStyle, DefiniteLength, Edges, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListScrollEvent, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine, SharedString, StatefulInteractiveElement, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity, Window, WindowControlArea, canvas, div, fill, font, img, list, outline, prelude` |
| `handle_external_deltas` | method | 4160–4253 | 94 | — | `impl WorkspaceWindow` |
| `handle_filter_key` | method | 7527–7576 | 50 | — | `impl WorkspaceWindow` |
| `handle_find_key` | method | 9482–9537 | 56 | — | `impl WorkspaceWindow` |
| `handle_global_search_key` | method | 6892–6962 | 71 | — | `impl WorkspaceWindow` |
| `handle_rename_key` | method | 6200–6322 | 123 | — | `impl WorkspaceWindow` |
| `handle_search_key` | method | 6879–6890 | 12 | — | `impl WorkspaceWindow` |
| `handle_spell_suggestion_key` | method | 9377–9410 | 34 | — | `impl WorkspaceWindow` |
| `handle_spotlight_key` | method | 7775–7885 | 111 | — | `impl WorkspaceWindow` |
| `handle_vault_switcher_key` | method | 7048–7142 | 95 | — | `impl WorkspaceWindow` |
| `history_button` | method | 20342–20370 | 29 | — | `impl WorkspaceWindow` |
| `impl Drop for WorkspaceWindow` | trait impl | 24952–24981 | 30 | — | — |
| `impl EditorBlockLayout` | impl | 1307–1311 | 5 | — | — |
| `impl EditorNumberShapeCache` | impl | 1673–1740 | 68 | — | — |
| `impl EditorPreparedBlockCache` | impl | 1532–1602 | 71 | — | — |
| `impl EditorShapedLineCache` | impl | 1604–1671 | 68 | — | — |
| `impl EditorSurface` | impl | 1765–1857 | 93 | — | — |
| `impl EditorTableMetricsCache` | impl | 1498–1530 | 33 | — | — |
| `impl EditorTextLayout` | impl | 1055–1292 | 238 | — | — |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 24983–25498 | 516 | — | — |
| `impl FileOperationKind` | impl | 1004–1022 | 19 | — | — |
| `impl Focusable for WorkspaceWindow` | trait impl | 25500–25504 | 5 | — | — |
| `impl FontSettingTarget` | impl | 880–889 | 10 | — | — |
| `impl PendingEditorBlockLayout` | impl | 1369–1379 | 11 | — | — |
| `impl Render for ControlTooltip` | trait impl | 1872–1886 | 15 | — | — |
| `impl Render for EditorSurface` | trait impl | 25512–26277 | 766 | — | — |
| `impl Render for TtsRenderQueueTooltip` | trait impl | 1919–1941 | 23 | — | — |
| `impl Render for WorkspaceWindow` | trait impl | 26279–26518 | 240 | — | — |
| `impl SettingsSection` | impl | 831–870 | 40 | — | — |
| `impl WorkspaceWindow` | impl | 2479–24950 | 22472 | — | — |
| `index_for_position` | method | 1271–1291 | 21 | — | `impl EditorTextLayout` |
| `inkvault_core::{DocumentId, FileId, Revision, SourceOffset,…` | use | 94–136 | 43 | — | `inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath, display_map::{CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns, MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at, visible_byte_to_source}, document::{CoordinateMapper, Document, EditOutcome, EditorAdapter, SourceTextEdit, encode_utf8, load_note_file}, external_workspace::{DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession, create_unsourced_mirror_entry, discard_external_entry, display_name_from_source, export_external_entry, export_external_entry_to, external_workspace_root, prepare_external_workspace, remove_external_entry_if_safe, reobserve_external_existence, save_external_session}, links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink}, markdown::{OutlineHeading, active_outline_index, source_line_index_at}, quick_open::{PathItem, PathItemKind}, save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic}, session::{AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE, DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_STEP, MinimapMode, RightPaneMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection, TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, next_read_aloud_style, read_aloud_style_label, save_settings, save_vault_session}, speech::{SpeechChunkPolicy, build_speech_plan_with_policy}, vault` |
| `inkvault_search_index::{IndexCommand, IndexDocument, IndexE…` | use | 137–141 | 5 | — | `inkvault_search_index::{IndexCommand, IndexDocument, IndexExpectedDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope, SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query` |
| `insert` | method | 1513–1529 | 17 | — | `impl EditorTableMetricsCache` |
| `insert_find_text` | method | 9893–9900 | 8 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 15778–15826 | 49 | — | `impl WorkspaceWindow` |
| `invalidate_search_dispatch` | method | 7937–7947 | 11 | — | `impl WorkspaceWindow` |
| `is_temporary_workspace` | method | 8020–8029 | 10 | — | `impl WorkspaceWindow` |
| `iteration27_rename_tests` | mod | 26598–26599 | 2 | — | — |
| `iteration33_table_layout_tests` | mod | 26595–26596 | 2 | — | — |
| `jump_scrollbar_from_pointer` | method | 13905–13935 | 31 | — | `impl WorkspaceWindow` |
| `keep_mine` | method | 15280–15308 | 29 | — | `impl WorkspaceWindow` |
| `keystroke_attempts_edit` | method | 10518–10530 | 13 | — | `impl WorkspaceWindow` |
| `landing` | mod | 672–672 | 1 | — | — |
| `landing::LandingWindow` | use | 673–673 | 1 | pub | `landing` |
| `leave_spotlight_scope` | method | 8423–8432 | 10 | — | `impl WorkspaceWindow` |
| `len` | method | 1056–1061 | 6 | — | `impl EditorTextLayout` |
| `lifecycle_helpers` | mod | 26586–26586 | 1 | — | — |
| `lifecycle_helpers::*` | use | 26587–26587 | 1 | — | `lifecycle_helpers` |
| `line_height` | method | 1063–1068 | 6 | — | `impl EditorTextLayout` |
| `live_find_matches` | method | 9830–9843 | 14 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 11809–11836 | 28 | — | `impl WorkspaceWindow` |
| `managed_mirror_forced_base` | method | 16248–16264 | 17 | — | `impl WorkspaceWindow` |
| `mark_decorations_dirty` | method | 15535–15537 | 3 | — | `impl WorkspaceWindow` |
| `mark_session_dirty` | method | 15453–15461 | 9 | — | `impl WorkspaceWindow` |
| `markdown_formatting_document` | method | 14404–14427 | 24 | — | `impl WorkspaceWindow` |
| `marked_text_range` | method | 25103–25140 | 38 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `maybe_autosave` | method | 11853–11874 | 22 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_find` | method | 9942–9975 | 34 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_minimap` | method | 10584–10663 | 80 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search` | method | 8639–8768 | 130 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search_highlights` | method | 8910–8955 | 46 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_spellcheck` | method | 8996–9056 | 61 | — | `impl WorkspaceWindow` |
| `maybe_persist_decorations` | method | 15539–15597 | 59 | — | `impl WorkspaceWindow` |
| `maybe_persist_session` | method | 15463–15522 | 60 | — | `impl WorkspaceWindow` |
| `maybe_reconcile_index_health` | method | 4507–4735 | 229 | — | `impl WorkspaceWindow` |
| `minimap_band_geometry` | method | 11652–11666 | 15 | — | `impl WorkspaceWindow` |
| `minimap_band_scale` | method | 11627–11635 | 9 | — | `impl WorkspaceWindow` |
| `minimap_bottom_padding_units` | method | 10790–10801 | 12 | — | `impl WorkspaceWindow` |
| `minimap_effective_max_columns` | method | 10665–10671 | 7 | — | `impl WorkspaceWindow` |
| `minimap_pointer_ratio` | method | 11674–11678 | 5 | — | `impl WorkspaceWindow` |
| `minimap_scroll_progress` | method | 10776–10788 | 13 | — | `impl WorkspaceWindow` |
| `minimap_should_reserve` | method | 10673–10694 | 22 | — | `impl WorkspaceWindow` |
| `minimap_total_rows` | method | 11668–11672 | 5 | — | `impl WorkspaceWindow` |
| `minimap_viewport_rows` | method | 10696–10774 | 79 | — | `impl WorkspaceWindow` |
| `move_filter_caret` | method | 7487–7489 | 3 | — | `impl WorkspaceWindow` |
| `move_filter_caret_to_edge` | method | 7491–7494 | 4 | — | `impl WorkspaceWindow` |
| `move_global_search_selection` | method | 7895–7914 | 20 | — | `impl WorkspaceWindow` |
| `move_search_input_caret` | method | 7629–7653 | 25 | — | `impl WorkspaceWindow` |
| `move_search_input_caret_to_edge` | method | 7655–7670 | 16 | — | `impl WorkspaceWindow` |
| `move_tab_by` | method | 15050–15068 | 19 | — | `impl WorkspaceWindow` |
| `move_vertical_caret_visual` | method | 6066–6139 | 74 | — | `impl WorkspaceWindow` |
| `navigate_find_match` | method | 10080–10130 | 51 | — | `impl WorkspaceWindow` |
| `navigate_history` | method | 4878–4916 | 39 | — | `impl WorkspaceWindow` |
| `navigate_to_file` | method | 4774–4824 | 51 | — | `impl WorkspaceWindow` |
| `new` | method | 1766–1783 | 18 | — | `impl EditorSurface` |
| `new` | method | 2480–2875 | 396 | pub | `impl WorkspaceWindow` |
| `new_folder_button` | method | 18814–18842 | 29 | — | `impl WorkspaceWindow` |
| `new_note_button` | method | 18784–18812 | 29 | — | `impl WorkspaceWindow` |
| `next_stamp` | method | 1533–1536 | 4 | — | `impl EditorPreparedBlockCache` |
| `next_stamp` | method | 1605–1608 | 4 | — | `impl EditorShapedLineCache` |
| `next_stamp` | method | 1674–1677 | 4 | — | `impl EditorNumberShapeCache` |
| `normalized_search_input_utf16_range` | method | 7159–7165 | 7 | — | `impl WorkspaceWindow` |
| `normalized_vault_switcher_utf16_range` | method | 6968–6974 | 7 | — | `impl WorkspaceWindow` |
| `on_close_tab` | method | 15144–15149 | 6 | — | `impl WorkspaceWindow` |
| `on_copy` | method | 14793–14810 | 18 | — | `impl WorkspaceWindow` |
| `on_cut` | method | 14811–14828 | 18 | — | `impl WorkspaceWindow` |
| `on_find_in_file` | method | 10319–10321 | 3 | — | `impl WorkspaceWindow` |
| `on_insert_separator` | method | 14580–14582 | 3 | — | `impl WorkspaceWindow` |
| `on_keep_mine` | method | 15310–15312 | 3 | — | `impl WorkspaceWindow` |
| `on_key_down` | method | 5399–5710 | 312 | — | `impl WorkspaceWindow` |
| `on_new_folder` | method | 15180–15184 | 5 | — | `impl WorkspaceWindow` |
| `on_new_note` | method | 15175–15179 | 5 | — | `impl WorkspaceWindow` |
| `on_next_tab` | method | 15151–15153 | 3 | — | `impl WorkspaceWindow` |
| `on_open_link` | method | 10304–10317 | 14 | — | `impl WorkspaceWindow` |
| `on_open_settings` | method | 10338–10340 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault` | method | 12419–12421 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault_manager` | method | 10342–10349 | 8 | — | `impl WorkspaceWindow` |
| `on_paste` | method | 14829–14846 | 18 | — | `impl WorkspaceWindow` |
| `on_paste_plain_text` | method | 14847–14867 | 21 | — | `impl WorkspaceWindow` |
| `on_previous_tab` | method | 15155–15157 | 3 | — | `impl WorkspaceWindow` |
| `on_quick_open` | method | 14220–14247 | 28 | — | `impl WorkspaceWindow` |
| `on_redo` | method | 14385–14392 | 8 | — | `impl WorkspaceWindow` |
| `on_reload_disk` | method | 15339–15341 | 3 | — | `impl WorkspaceWindow` |
| `on_rename_selected` | method | 6868–6877 | 10 | — | `impl WorkspaceWindow` |
| `on_save_copy` | method | 15377–15379 | 3 | — | `impl WorkspaceWindow` |
| `on_save_note` | method | 14323–14375 | 53 | — | `impl WorkspaceWindow` |
| `on_search_all` | method | 14273–14275 | 3 | — | `impl WorkspaceWindow` |
| `on_select_all` | method | 14868–14887 | 20 | — | `impl WorkspaceWindow` |
| `on_toggle_bold` | method | 14533–14535 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_code_block` | method | 14559–14566 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_editor_focus` | method | 12939–12946 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_find_replace` | method | 10323–10336 | 14 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_1` | method | 14568–14570 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_2` | method | 14572–14574 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_3` | method | 14576–14578 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_inline_code` | method | 14550–14557 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_italic` | method | 14537–14539 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_sidebar` | method | 12948–12950 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_strikethrough` | method | 14541–14548 | 8 | — | `impl WorkspaceWindow` |
| `on_tree_click` | method | 5056–5086 | 31 | — | `impl WorkspaceWindow` |
| `on_tree_double_click` | method | 5103–5118 | 16 | — | `impl WorkspaceWindow` |
| `on_undo` | method | 14377–14384 | 8 | — | `impl WorkspaceWindow` |
| `on_zoom_in` | method | 10351–10355 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_out` | method | 10357–10361 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_reset` | method | 10363–10367 | 5 | — | `impl WorkspaceWindow` |
| `open_context_menu` | method | 5120–5126 | 7 | — | `impl WorkspaceWindow` |
| `open_empty_tab` | method | 4831–4843 | 13 | — | `impl WorkspaceWindow` |
| `open_find_in_file` | method | 9423–9432 | 10 | — | `impl WorkspaceWindow` |
| `open_find_replace` | method | 9434–9445 | 12 | — | `impl WorkspaceWindow` |
| `open_known_vault` | method | 13245–13252 | 8 | — | `impl WorkspaceWindow` |
| `open_link_at` | method | 10248–10302 | 55 | — | `impl WorkspaceWindow` |
| `open_settings` | method | 13269–13294 | 26 | — | `impl WorkspaceWindow` |
| `open_tree_context_menu` | method | 5128–5142 | 15 | — | `impl WorkspaceWindow` |
| `open_vault_manager` | method | 13254–13267 | 14 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_plugin_commands` | method | 17410–17436 | 27 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_system_keys` | method | 17399–17408 | 10 | — | `impl WorkspaceWindow` |
| `page_control` | method | 20267–20315 | 49 | — | `impl WorkspaceWindow` |
| `page_editor_viewport` | method | 11185–11251 | 67 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard` | method | 14723–14733 | 11 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_inner` | method | 14740–14774 | 35 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_literal` | method | 14735–14738 | 4 | — | `impl WorkspaceWindow` |
| `paste_filter_clipboard` | method | 7595–7603 | 9 | — | `impl WorkspaceWindow` |
| `paste_find_clipboard` | method | 9845–9859 | 15 | — | `impl WorkspaceWindow` |
| `paste_rename_clipboard` | method | 6347–6357 | 11 | — | `impl WorkspaceWindow` |
| `paste_search_input_clipboard` | method | 14707–14713 | 7 | — | `impl WorkspaceWindow` |
| `paste_vault_switcher_clipboard` | method | 14663–14671 | 9 | — | `impl WorkspaceWindow` |
| `persist_app_settings` | method | 12828–12838 | 11 | — | `impl WorkspaceWindow` |
| `persist_vault_metadata` | method | 12790–12798 | 9 | — | `impl WorkspaceWindow` |
| `persist_vault_presentation` | method | 12800–12826 | 27 | — | `impl WorkspaceWindow` |
| `place_manual_flat_file_path_after` | method | 12592–12626 | 35 | — | `impl WorkspaceWindow` |
| `place_manual_tree_path_after` | method | 12538–12590 | 53 | — | `impl WorkspaceWindow` |
| `platform_edit_applied` | method | 5759–5783 | 25 | — | `impl WorkspaceWindow` |
| `plugin_manifest_color` | fn | 894–908 | 15 | — | — |
| `plugins` | mod | 2473–2473 | 1 | — | — |
| `position_for_index` | method | 1079–1091 | 13 | — | `impl EditorTextLayout` |
| `preference` | method | 845–856 | 12 | — | `impl SettingsSection` |
| `prepare_editor_surface` | method | 20613–20781 | 169 | — | `impl WorkspaceWindow` |
| `prepare_search_result_rows` | method | 19068–19118 | 51 | — | `impl WorkspaceWindow` |
| `progress_message` | method | 1014–1021 | 8 | — | `impl FileOperationKind` |
| `projection_generation` | method | 1785–1795 | 11 | — | `impl EditorSurface` |
| `prune` | method | 1586–1601 | 16 | — | `impl EditorPreparedBlockCache` |
| `prune` | method | 1655–1670 | 16 | — | `impl EditorShapedLineCache` |
| `prune` | method | 1724–1739 | 16 | — | `impl EditorNumberShapeCache` |
| `prune_unreferenced_clean_documents` | method | 15411–15419 | 9 | — | `impl WorkspaceWindow` |
| `queue_active_caret_reveal_after_layout` | method | 5823–5843 | 21 | — | `impl WorkspaceWindow` |
| `queue_managed_mirror_flush` | method | 16266–16269 | 4 | — | `impl WorkspaceWindow` |
| `queue_save` | method | 11876–11925 | 50 | — | `impl WorkspaceWindow` |
| `rail_button` | method | 21841–21894 | 54 | — | `impl WorkspaceWindow` |
| `rail_flat_files_button` | method | 18592–18607 | 16 | — | `impl WorkspaceWindow` |
| `rail_open_vault_button` | method | 18569–18590 | 22 | — | `impl WorkspaceWindow` |
| `rail_plugin_button` | method | 18609–18660 | 52 | — | `impl WorkspaceWindow` |
| `rail_plugin_overflow_button` | method | 18662–18708 | 47 | — | `impl WorkspaceWindow` |
| `rail_search_button` | method | 18548–18567 | 20 | — | `impl WorkspaceWindow` |
| `range_row_rects` | method | 1187–1269 | 83 | — | `impl EditorTextLayout` |
| `read_aloud` | mod | 2477–2477 | 1 | — | — |
| `read_aloud_helpers` | mod | 26545–26545 | 1 | — | — |
| `read_aloud_helpers::*` | use | 26546–26546 | 1 | — | `read_aloud_helpers` |
| `rebase_spellcheck_cache_after_edit` | method | 5741–5757 | 17 | — | `impl WorkspaceWindow` |
| `reconcile_manual_created_paths` | method | 12628–12654 | 27 | — | `impl WorkspaceWindow` |
| `record_editor_page_target` | method | 11525–11570 | 46 | — | `impl WorkspaceWindow` |
| `refresh_external_quick_open_items` | method | 8150–8185 | 36 | — | `impl WorkspaceWindow` |
| `refresh_global_search_fast` | method | 8339–8381 | 43 | — | `impl WorkspaceWindow` |
| `refresh_spotlight_fast` | method | 8187–8337 | 151 | — | `impl WorkspaceWindow` |
| `reindex_vault_deltas` | method | 4255–4466 | 212 | — | `impl WorkspaceWindow` |
| `release_filter_fields` | method | 7405–7414 | 10 | — | `impl WorkspaceWindow` |
| `reload_disk` | method | 15314–15337 | 24 | — | `impl WorkspaceWindow` |
| `reload_document_preserving_view` | method | 4074–4122 | 49 | — | `impl WorkspaceWindow` |
| `remove_external_entry_now` | method | 16149–16188 | 40 | — | `impl WorkspaceWindow` |
| `remove_vault_metadata_path_prefix` | method | 12507–12536 | 30 | — | `impl WorkspaceWindow` |
| `rename_helpers` | mod | 26529–26529 | 1 | — | — |
| `rename_helpers::*` | use | 26530–26530 | 1 | — | `rename_helpers` |
| `render` | method | 1873–1885 | 13 | — | `impl Render for ControlTooltip` |
| `render` | method | 1920–1940 | 21 | — | `impl Render for TtsRenderQueueTooltip` |
| `render` | method | 25513–26276 | 764 | — | `impl Render for EditorSurface` |
| `render` | method | 26280–26517 | 238 | — | `impl Render for WorkspaceWindow` |
| `render_activity_rail` | method | 21795–21839 | 45 | — | `impl WorkspaceWindow` |
| `render_activity_rail_plugin_overflow` | method | 18710–18782 | 73 | — | `impl WorkspaceWindow` |
| `render_conflict_banner` | method | 21586–21643 | 58 | — | `impl WorkspaceWindow` |
| `render_context_menu` | method | 24111–24780 | 670 | — | `impl WorkspaceWindow` |
| `render_document_breadcrumbs` | method | 19644–19802 | 159 | — | `impl WorkspaceWindow` |
| `render_document_more_control` | method | 20143–20171 | 29 | — | `impl WorkspaceWindow` |
| `render_editor` | method | 20783–20865 | 83 | — | `impl WorkspaceWindow` |
| `render_editor_focus_control` | method | 20317–20340 | 24 | — | `impl WorkspaceWindow` |
| `render_editor_page_controls` | method | 20246–20265 | 20 | — | `impl WorkspaceWindow` |
| `render_external_close_prompt` | method | 24782–24928 | 147 | — | `impl WorkspaceWindow` |
| `render_file_tooltip_overlay` | method | 13106–13232 | 127 | — | `impl WorkspaceWindow` |
| `render_filter_field` | method | 17542–17729 | 188 | — | `impl WorkspaceWindow` |
| `render_find_field` | method | 20984–21111 | 128 | — | `impl WorkspaceWindow` |
| `render_find_in_file` | method | 21113–21584 | 472 | — | `impl WorkspaceWindow` |
| `render_flat_files` | method | 16903–17397 | 495 | — | `impl WorkspaceWindow` |
| `render_font_picker` | method | 22934–23074 | 141 | — | `impl WorkspaceWindow` |
| `render_global_search` | method | 19206–19642 | 437 | — | `impl WorkspaceWindow` |
| `render_notice` | method | 24930–24949 | 20 | — | `impl WorkspaceWindow` |
| `render_outline_pane` | method | 18104–18220 | 117 | — | `impl WorkspaceWindow` |
| `render_right_pane` | method | 17898–17990 | 93 | — | `impl WorkspaceWindow` |
| `render_right_pane_body` | method | 18015–18029 | 15 | — | `impl WorkspaceWindow` |
| `render_right_pane_header` | method | 17992–18013 | 22 | — | `impl WorkspaceWindow` |
| `render_right_pane_switcher` | method | 18306–18326 | 21 | — | `impl WorkspaceWindow` |
| `render_scrollbar` | method | 14147–14219 | 73 | — | `impl WorkspaceWindow` |
| `render_search_correction_strip` | method | 18943–19028 | 86 | — | `impl WorkspaceWindow` |
| `render_search_stats_strip` | method | 19030–19066 | 37 | — | `impl WorkspaceWindow` |
| `render_settings_content` | method | 23166–23897 | 732 | — | `impl WorkspaceWindow` |
| `render_settings_overlay` | method | 23899–24040 | 142 | — | `impl WorkspaceWindow` |
| `render_sidebar` | method | 17731–17896 | 166 | — | `impl WorkspaceWindow` |
| `render_sidebar_filter` | method | 17526–17540 | 15 | — | `impl WorkspaceWindow` |
| `render_spell_suggestion_menu` | method | 24042–24109 | 68 | — | `impl WorkspaceWindow` |
| `render_spotlight` | method | 22078–22560 | 483 | — | `impl WorkspaceWindow` |
| `render_spotlight_content_row` | method | 21971–22066 | 96 | — | `impl WorkspaceWindow` |
| `render_spotlight_row` | method | 21896–21969 | 74 | — | `impl WorkspaceWindow` |
| `render_spotlight_section_header` | method | 22068–22076 | 9 | — | `impl WorkspaceWindow` |
| `render_status` | method | 21661–21793 | 133 | — | `impl WorkspaceWindow` |
| `render_tabbar` | method | 19917–20141 | 225 | — | `impl WorkspaceWindow` |
| `render_topbar` | method | 19804–19915 | 112 | — | `impl WorkspaceWindow` |
| `render_tree` | method | 16379–16901 | 523 | — | `impl WorkspaceWindow` |
| `render_vault_switcher` | method | 22646–22832 | 187 | — | `impl WorkspaceWindow` |
| `render_vault_switcher_search_field` | method | 22562–22644 | 83 | — | `impl WorkspaceWindow` |
| `reobserve_external_existence_if_stale` | method | 8069–8102 | 34 | — | `impl WorkspaceWindow` |
| `reorder_activity_rail_item` | method | 17498–17524 | 27 | — | `impl WorkspaceWindow` |
| `replace_active_find_match` | method | 9539–9569 | 31 | — | `impl WorkspaceWindow` |
| `replace_active_find_match_and_navigate` | method | 9571–9628 | 58 | — | `impl WorkspaceWindow` |
| `replace_all_find_matches` | method | 9637–9659 | 23 | — | `impl WorkspaceWindow` |
| `replace_and_mark_text_in_range` | method | 25240–25334 | 95 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_filter_text` | method | 7496–7508 | 13 | — | `impl WorkspaceWindow` |
| `replace_find_text` | method | 9902–9925 | 24 | — | `impl WorkspaceWindow` |
| `replace_search_input_text` | method | 7702–7753 | 52 | — | `impl WorkspaceWindow` |
| `replace_spelling` | method | 9336–9375 | 40 | — | `impl WorkspaceWindow` |
| `replace_text_in_range` | method | 25167–25238 | 72 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_vault_switcher_text` | method | 6999–7046 | 48 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll` | method | 11006–11017 | 12 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_centred` | method | 11048–11056 | 9 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_to_offset` | method | 11019–11046 | 28 | — | `impl WorkspaceWindow` |
| `request_close_other_tabs` | method | 14939–14956 | 18 | — | `impl WorkspaceWindow` |
| `request_close_tab` | method | 15070–15119 | 50 | — | `impl WorkspaceWindow` |
| `request_close_tabs` | method | 14970–15008 | 39 | — | `impl WorkspaceWindow` |
| `request_close_tabs_to_the_right` | method | 14958–14968 | 11 | — | `impl WorkspaceWindow` |
| `request_context_menu_spelling` | method | 9193–9226 | 34 | — | `impl WorkspaceWindow` |
| `request_editor_scroll_tween` | method | 11058–11075 | 18 | — | `impl WorkspaceWindow` |
| `request_external_observation` | method | 4031–4047 | 17 | — | `impl WorkspaceWindow` |
| `request_flat_previews` | method | 15906–15995 | 90 | — | `impl WorkspaceWindow` |
| `request_outline_center` | method | 13379–13386 | 8 | — | `impl WorkspaceWindow` |
| `request_remove_external_entry` | method | 16190–16211 | 22 | — | `impl WorkspaceWindow` |
| `request_sidebar_reveal_for_active_file` | method | 15710–15730 | 21 | — | `impl WorkspaceWindow` |
| `request_spell_suggestions` | method | 9159–9191 | 33 | — | `impl WorkspaceWindow` |
| `request_vault_switch` | method | 12207–12298 | 92 | — | `impl WorkspaceWindow` |
| `reset_caret_blink` | method | 3198–3201 | 4 | — | `impl WorkspaceWindow` |
| `reset_minimap_for_navigation` | method | 10550–10558 | 9 | — | `impl WorkspaceWindow` |
| `resolve_find_reveal_anchor` | method | 10041–10063 | 23 | — | `impl WorkspaceWindow` |
| `restore_active_view_state` | method | 5006–5054 | 49 | — | `impl WorkspaceWindow` |
| `restore_pending_flat_scroll` | method | 16011–16023 | 13 | — | `impl WorkspaceWindow` |
| `restore_pending_tree_scroll` | method | 15997–16009 | 13 | — | `impl WorkspaceWindow` |
| `revalidate_active_document_on_activation` | method | 4049–4072 | 24 | — | `impl WorkspaceWindow` |
| `revalidate_loaded_documents_from_hints` | method | 4124–4158 | 35 | — | `impl WorkspaceWindow` |
| `reveal_active_caret` | method | 5963–6064 | 102 | — | `impl WorkspaceWindow` |
| `reveal_editor_source_offset` | method | 10198–10223 | 26 | — | `impl WorkspaceWindow` |
| `reveal_find_match` | method | 10132–10149 | 18 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6851–6866 | 16 | — | `impl WorkspaceWindow` |
| `reveal_pending_flat_file` | method | 15873–15889 | 17 | — | `impl WorkspaceWindow` |
| `reveal_pending_tree_file` | method | 15851–15871 | 21 | — | `impl WorkspaceWindow` |
| `reveal_search_results_page_when_visible` | method | 19120–19147 | 28 | — | `impl WorkspaceWindow` |
| `reveal_selected_search_result` | method | 19166–19183 | 18 | — | `impl WorkspaceWindow` |
| `reveal_spoken_document` | method | 3348–3379 | 32 | — | `impl WorkspaceWindow` |
| `rewrite_vault_metadata_path_prefix` | method | 12467–12505 | 39 | — | `impl WorkspaceWindow` |
| `right_pane_content` | method | 18031–18035 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_mode_button` | method | 18328–18356 | 29 | — | `impl WorkspaceWindow` |
| `right_pane_outline` | method | 18037–18083 | 47 | — | `impl WorkspaceWindow` |
| `right_pane_resize_owns_cursor` | method | 13414–13418 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_visible` | method | 13344–13353 | 10 | — | `impl WorkspaceWindow` |
| `save_copy` | method | 15343–15375 | 33 | — | `impl WorkspaceWindow` |
| `schedule_decorations_write` | method | 15524–15533 | 10 | — | `impl WorkspaceWindow` |
| `schedule_session_write` | method | 15444–15451 | 8 | — | `impl WorkspaceWindow` |
| `scroll_editor_from_minimap_wheel` | method | 11157–11183 | 27 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 20582–20611 | 30 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 10823–10844 | 22 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line` | method | 10803–10821 | 19 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line_centred` | method | 10846–10874 | 29 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_top` | method | 20490–20558 | 69 | — | `impl WorkspaceWindow` |
| `scroll_to_active_find_match` | method | 10157–10196 | 40 | — | `impl WorkspaceWindow` |
| `scrollbar_metrics` | method | 13734–13879 | 146 | — | `impl WorkspaceWindow` |
| `scrollbar_track_progress` | method | 11637–11650 | 14 | — | `impl WorkspaceWindow` |
| `search_accepts_platform_input` | method | 7144–7146 | 3 | — | `impl WorkspaceWindow` |
| `search_as_typed` | method | 7949–7962 | 14 | — | `impl WorkspaceWindow` |
| `search_captures_keyboard` | method | 7148–7157 | 10 | — | `impl WorkspaceWindow` |
| `search_helpers` | mod | 615–615 | 1 | — | — |
| `search_helpers::*` | use | 616–616 | 1 | — | `search_helpers` |
| `search_input_adjacent_caret_utf16` | method | 7610–7627 | 18 | — | `impl WorkspaceWindow` |
| `search_input_caret_utf16` | method | 7167–7179 | 13 | — | `impl WorkspaceWindow` |
| `search_input_selected_text` | method | 14681–14689 | 9 | — | `impl WorkspaceWindow` |
| `search_input_utf16_for_point` | method | 7190–7213 | 24 | — | `impl WorkspaceWindow` |
| `search_input_word_utf16` | method | 7258–7265 | 8 | — | `impl WorkspaceWindow` |
| `search_options_changed` | method | 7980–7996 | 17 | — | `impl WorkspaceWindow` |
| `search_query_mutated` | method | 7672–7688 | 17 | — | `impl WorkspaceWindow` |
| `select_all_editor` | method | 14776–14791 | 16 | — | `impl WorkspaceWindow` |
| `select_all_filter` | method | 7605–7608 | 4 | — | `impl WorkspaceWindow` |
| `select_all_find` | method | 9884–9891 | 8 | — | `impl WorkspaceWindow` |
| `select_all_rename` | method | 6359–6366 | 8 | — | `impl WorkspaceWindow` |
| `select_all_search_input` | method | 14715–14721 | 7 | — | `impl WorkspaceWindow` |
| `select_all_vault_switcher` | method | 14673–14679 | 7 | — | `impl WorkspaceWindow` |
| `selected_text_range` | method | 25036–25101 | 66 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `set_editor_font_size` | method | 10411–10426 | 16 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 9927–9940 | 14 | — | `impl WorkspaceWindow` |
| `set_font_family` | method | 22863–22878 | 16 | — | `impl WorkspaceWindow` |
| `set_right_pane_mode` | method | 13388–13402 | 15 | — | `impl WorkspaceWindow` |
| `set_right_pane_visible` | method | 13359–13377 | 19 | — | `impl WorkspaceWindow` |
| `set_search_input_selection` | method | 7181–7188 | 8 | — | `impl WorkspaceWindow` |
| `set_sidebar_sort` | method | 12901–12933 | 33 | — | `impl WorkspaceWindow` |
| `set_sidebar_visible` | method | 12840–12848 | 9 | — | `impl WorkspaceWindow` |
| `set_tab_color` | method | 15028–15048 | 21 | — | `impl WorkspaceWindow` |
| `set_tree_label` | method | 15599–15612 | 14 | — | `impl WorkspaceWindow` |
| `set_vault_switcher_selection` | method | 6990–6997 | 8 | — | `impl WorkspaceWindow` |
| `settings` | mod | 891–891 | 1 | — | — |
| `settings::SettingsWindow` | use | 892–892 | 1 | pub | `settings` |
| `settings_button` | method | 23076–23100 | 25 | — | `impl WorkspaceWindow` |
| `settings_font_button` | method | 22892–22932 | 41 | — | `impl WorkspaceWindow` |
| `settings_nav_item` | method | 23102–23130 | 29 | — | `impl WorkspaceWindow` |
| `settings_row` | method | 23132–23164 | 33 | — | `impl WorkspaceWindow` |
| `settle_editor_page_history` | method | 11584–11601 | 18 | — | `impl WorkspaceWindow` |
| `show_file_tree` | method | 12850–12865 | 16 | — | `impl WorkspaceWindow` |
| `show_find_event` | method | 3245–3259 | 15 | — | `impl WorkspaceWindow` |
| `show_flat_files` | method | 12867–12873 | 7 | — | `impl WorkspaceWindow` |
| `show_notice` | method | 3203–3208 | 6 | — | `impl WorkspaceWindow` |
| `show_read_only_edit_notice` | method | 10532–10548 | 17 | — | `impl WorkspaceWindow` |
| `sidebar_filter_folded` | method | 7335–7345 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_follow_button` | method | 18399–18427 | 29 | — | `impl WorkspaceWindow` |
| `sidebar_resize_owns_cursor` | method | 13309–13319 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_settings_button` | method | 18524–18546 | 23 | — | `impl WorkspaceWindow` |
| `source` | method | 1005–1012 | 8 | — | `impl FileOperationKind` |
| `spawn_create` | method | 15185–15189 | 5 | — | `impl WorkspaceWindow` |
| `spawn_create_with_parent` | method | 15201–15278 | 78 | — | `impl WorkspaceWindow` |
| `spawn_external_export` | method | 14318–14321 | 4 | — | `impl WorkspaceWindow` |
| `spawn_external_export_target` | method | 14276–14316 | 41 | — | `impl WorkspaceWindow` |
| `spawn_external_reconcile` | method | 16095–16109 | 15 | — | `impl WorkspaceWindow` |
| `spawn_file_operation` | method | 6658–6771 | 114 | — | `impl WorkspaceWindow` |
| `spawn_import_external_paths` | method | 3290–3338 | 49 | — | `impl WorkspaceWindow` |
| `spawn_open_note` | method | 4826–4829 | 4 | — | `impl WorkspaceWindow` |
| `spawn_workspace_switch` | method | 12328–12402 | 75 | — | `impl WorkspaceWindow` |
| `spell_suggestion_request_at` | method | 9117–9157 | 41 | — | `impl WorkspaceWindow` |
| `spoken_row_extent` | method | 1133–1185 | 53 | — | `impl EditorTextLayout` |
| `start_pending_editor_scroll_tween` | method | 11077–11155 | 79 | — | `impl WorkspaceWindow` |
| `starts_a_wrapped_row` | method | 1093–1114 | 22 | — | `impl EditorTextLayout` |
| `status_bar_inset` | method | 21645–21659 | 15 | — | `impl WorkspaceWindow` |
| `status_right_pane_toggle` | method | 18358–18397 | 40 | — | `impl WorkspaceWindow` |
| `status_sidebar_toggle` | method | 18905–18941 | 37 | — | `impl WorkspaceWindow` |
| `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet…` | use | 142–151 | 10 | — | `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, VecDeque}, ops::Range, path::PathBuf, rc::Rc, sync::Arc, thread, time` |
| `step_editor_font_size` | method | 10401–10409 | 9 | — | `impl WorkspaceWindow` |
| `stop_editor_drag_autoscroll` | method | 5374–5376 | 3 | — | `impl WorkspaceWindow` |
| `sync_editor_focus_mode_panels` | method | 20179–20204 | 26 | — | `impl WorkspaceWindow` |
| `sync_editor_list` | method | 20372–20488 | 117 | — | `impl WorkspaceWindow` |
| `sync_editor_top_anchor` | method | 10986–10991 | 6 | — | `impl WorkspaceWindow` |
| `sync_flat_list_rows` | method | 15649–15681 | 33 | — | `impl WorkspaceWindow` |
| `sync_media_session` | method | 3432–3489 | 58 | — | `impl WorkspaceWindow` |
| `sync_outline_list_rows` | method | 18222–18265 | 44 | — | `impl WorkspaceWindow` |
| `sync_reveal_to_active_cursor` | method | 5804–5821 | 18 | — | `impl WorkspaceWindow` |
| `sync_search_results_list` | method | 19149–19164 | 16 | — | `impl WorkspaceWindow` |
| `sync_session_model` | method | 15421–15442 | 22 | — | `impl WorkspaceWindow` |
| `sync_tree_list_rows` | method | 15614–15647 | 34 | — | `impl WorkspaceWindow` |
| `table_layout` | mod | 25506–25506 | 1 | — | — |
| `table_layout::*` | use | 25507–25507 | 1 | — | `table_layout` |
| `tests` | mod | 26592–26593 | 2 | — | — |
| `text` | method | 1370–1378 | 9 | — | `impl PendingEditorBlockLayout` |
| `text_for_range` | method | 24984–25034 | 51 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `text_measure` | mod | 669–669 | 1 | — | — |
| `text_measure::*` | use | 670–670 | 1 | — | `text_measure` |
| `text_utf16` | mod | 26526–26526 | 1 | pub(crate) | — |
| `text_utf16::*` | use | 26527–26527 | 1 | — | `text_utf16` |
| `tick` | method | 2877–3196 | 320 | — | `impl WorkspaceWindow` |
| `tick_editor_drag_autoscroll` | method | 5338–5372 | 35 | — | `impl WorkspaceWindow` |
| `title` | method | 832–843 | 12 | — | `impl SettingsSection` |
| `title` | method | 881–888 | 8 | — | `impl FontSettingTarget` |
| `toggle_editor_focus_mode` | method | 20206–20244 | 39 | — | `impl WorkspaceWindow` |
| `toggle_editor_width_mode` | method | 10490–10503 | 14 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 10151–10155 | 5 | — | `impl WorkspaceWindow` |
| `toggle_find_replace_row` | method | 9447–9453 | 7 | — | `impl WorkspaceWindow` |
| `toggle_loose_search` | method | 7998–8003 | 6 | — | `impl WorkspaceWindow` |
| `toggle_read_only_mode` | method | 10467–10488 | 22 | — | `impl WorkspaceWindow` |
| `toggle_reading_mode` | method | 10428–10447 | 20 | — | `impl WorkspaceWindow` |
| `toggle_regex_search` | method | 8005–8008 | 4 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 13355–13357 | 3 | — | `impl WorkspaceWindow` |
| `toggle_search_case` | method | 8010–8013 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_whole_word` | method | 8015–8018 | 4 | — | `impl WorkspaceWindow` |
| `toggle_show_markdown_source` | method | 10449–10465 | 17 | — | `impl WorkspaceWindow` |
| `toggle_sidebar` | method | 12935–12937 | 3 | — | `impl WorkspaceWindow` |
| `toggle_sidebar_follow_active` | method | 15828–15849 | 22 | — | `impl WorkspaceWindow` |
| `toggle_tab_lock` | method | 15010–15026 | 17 | — | `impl WorkspaceWindow` |
| `toggle_task_checkbox_at` | method | 5144–5175 | 32 | — | `impl WorkspaceWindow` |
| `toggle_tree_folder` | method | 5088–5101 | 14 | — | `impl WorkspaceWindow` |
| `toggle_vault_switcher` | method | 12952–12968 | 17 | — | `impl WorkspaceWindow` |
| `top_vault_selector` | method | 18844–18903 | 60 | — | `impl WorkspaceWindow` |
| `tree_sort_button` | method | 18429–18458 | 30 | — | `impl WorkspaceWindow` |
| `typography_generation` | method | 1797–1817 | 21 | — | `impl EditorSurface` |
| `ui_scale` | mod | 26542–26542 | 1 | — | — |
| `ui_scale::*` | use | 26543–26543 | 1 | — | `ui_scale` |
| `unmark_text` | method | 25142–25165 | 24 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `update_activity_rail_drag` | method | 17452–17468 | 17 | — | `impl WorkspaceWindow` |
| `update_editor_drag_autoscroll` | method | 5297–5336 | 40 | — | `impl WorkspaceWindow` |
| `update_filter_drag` | method | 7459–7481 | 23 | — | `impl WorkspaceWindow` |
| `update_find_field_drag` | method | 20958–20982 | 25 | — | `impl WorkspaceWindow` |
| `update_minimap_drag` | method | 11736–11780 | 45 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 13420–13434 | 15 | — | `impl WorkspaceWindow` |
| `update_scrollbar_drag` | method | 14103–14132 | 30 | — | `impl WorkspaceWindow` |
| `update_search_input_drag` | method | 7267–7287 | 21 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 13321–13333 | 13 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 12670–12686 | 17 | — | `impl WorkspaceWindow` |
| `vault_display_name` | method | 3381–3390 | 10 | — | `impl WorkspaceWindow` |
| `vault_paths` | mod | 26589–26589 | 1 | — | — |
| `vault_paths::*` | use | 26590–26590 | 1 | — | `vault_paths` |
| `vault_switcher_accepts_platform_input` | method | 6964–6966 | 3 | — | `impl WorkspaceWindow` |
| `vault_switcher_caret_utf16` | method | 6976–6988 | 13 | — | `impl WorkspaceWindow` |
| `vault_switcher_selected_text` | method | 14632–14641 | 10 | — | `impl WorkspaceWindow` |
| `zoom_shortcut_targets_editor` | method | 10369–10399 | 31 | — | `impl WorkspaceWindow` |

</details>

<a id="f15-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f16"></a>

## File 17 — `crates/app/src/ui/window/plugins.rs`

<a id="f16-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 872 |
| Bytes | 40233 (39.3 KiB) |
| Top-level items | 6 |
| Items (nested included) | 16 |
| Functions & methods | 10 |
| Free functions | 0 — 0 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 11 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 865 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 8–872 | 865 | 99.2% | 10 items |

<a id="f16-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| method | 10 | 854 | 97.9% |
| impl | 1 | 865 | 99.2% |
| use | 1 | 1 | 0.1% |
| module attr | 4 | 4 | 0.5% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 10 — `&self` 0, `&mut self` 10, `self` 0, no receiver 0, `async` 0
- **Visibility**: 0 `pub`, 7 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 9 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 11 (0.0%) of documentable items

<a id="f16-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! A feature slice of `impl WorkspaceWindow`, moved out of `wi… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! The methods are moved verbatim. Inherent methods resolve by… 
     4–4            1  module attr   —            //! `mod.rs` is still callable from here; only what the parent…  
     6–6            1  use           —            super::*                                                         
     8–872        865  impl          —            impl WorkspaceWindow                                             → [impl](#f16-at-8)
```

<a id="f16-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl WorkspaceWindow`](#f16-at-8) | impl | 8–872 | 865 | 99.2% | 10 | 10 |

<a id="f16-at-8"></a>

#### `impl WorkspaceWindow` — lines 8–872 · 865 lines · 10 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 9–33 | 25 | — | &mut self | 5 | 1 | `plugin_transform_preflight` | — |
| 35–71 | 37 | pub(super) | &mut self | 2 | 1 | `open_plugin_command_picker_or_run` | — |
| 73–141 | 69 | pub(super) | &mut self | 6 | 4 | `reload_plugin_catalog` | — |
| 143–191 | 49 | pub(super) | &mut self | 3 | 2 | `run_plugin_command` | — |
| 193–300 | 108 | pub(super) | &mut self | 11 | 5 | `apply_plugin_result` | 1 await |
| 302–311 | 10 | — | &mut self | 1 | 1 | `record_plugin_fault` | — |
| 313–319 | 7 | pub(super) | &mut self | 1 | 1 | `cancel_transform_preview` | — |
| 321–360 | 40 | — | &mut self | 7 | 4 | `apply_transform_preview` | — |
| 362–586 | 225 | pub(super) | &mut self | 1 | 3 | `render_plugin_command_picker` | — |
| 588–871 | 284 | pub(super) | &mut self | 3 | 4 | `render_transform_preview` | — |

<a id="f16-traits"></a>

### Traits

_No trait definitions._

<a id="f16-fns"></a>

### Free functions

_No free functions._

<a id="f16-types"></a>

### Types

_No type definitions._

<a id="f16-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f16-mods"></a>

### Modules

_No modules._

<a id="f16-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f16-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f16-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 588–871 | 284 | pub(super) | &mut self | 3 | 4 | `render_transform_preview` | `impl WorkspaceWindow` |
| 362–586 | 225 | pub(super) | &mut self | 1 | 3 | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 193–300 | 108 | pub(super) | &mut self | 11 | 5 | `apply_plugin_result` | `impl WorkspaceWindow` |
| 73–141 | 69 | pub(super) | &mut self | 6 | 4 | `reload_plugin_catalog` | `impl WorkspaceWindow` |
| 143–191 | 49 | pub(super) | &mut self | 3 | 2 | `run_plugin_command` | `impl WorkspaceWindow` |
| 321–360 | 40 | — | &mut self | 7 | 4 | `apply_transform_preview` | `impl WorkspaceWindow` |
| 35–71 | 37 | pub(super) | &mut self | 2 | 1 | `open_plugin_command_picker_or_run` | `impl WorkspaceWindow` |
| 9–33 | 25 | — | &mut self | 5 | 1 | `plugin_transform_preflight` | `impl WorkspaceWindow` |
| 302–311 | 10 | — | &mut self | 1 | 1 | `record_plugin_fault` | `impl WorkspaceWindow` |
| 313–319 | 7 | pub(super) | &mut self | 1 | 1 | `cancel_transform_preview` | `impl WorkspaceWindow` |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 193–300 | 108 | 5 | 11 | `apply_plugin_result` | `impl WorkspaceWindow` |
| 588–871 | 284 | 4 | 3 | `render_transform_preview` | `impl WorkspaceWindow` |
| 73–141 | 69 | 4 | 6 | `reload_plugin_catalog` | `impl WorkspaceWindow` |
| 321–360 | 40 | 4 | 7 | `apply_transform_preview` | `impl WorkspaceWindow` |
| 362–586 | 225 | 3 | 1 | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 143–191 | 49 | 2 | 3 | `run_plugin_command` | `impl WorkspaceWindow` |
| 35–71 | 37 | 1 | 2 | `open_plugin_command_picker_or_run` | `impl WorkspaceWindow` |
| 9–33 | 25 | 1 | 5 | `plugin_transform_preflight` | `impl WorkspaceWindow` |
| 302–311 | 10 | 1 | 1 | `record_plugin_fault` | `impl WorkspaceWindow` |
| 313–319 | 7 | 1 | 1 | `cancel_transform_preview` | `impl WorkspaceWindow` |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 193–300 | 108 | 11 | 12 | 5 | `apply_plugin_result` | `impl WorkspaceWindow` |
| 321–360 | 40 | 7 | 8 | 4 | `apply_transform_preview` | `impl WorkspaceWindow` |
| 73–141 | 69 | 6 | 7 | 4 | `reload_plugin_catalog` | `impl WorkspaceWindow` |
| 9–33 | 25 | 5 | 6 | 1 | `plugin_transform_preflight` | `impl WorkspaceWindow` |
| 588–871 | 284 | 3 | 4 | 4 | `render_transform_preview` | `impl WorkspaceWindow` |
| 143–191 | 49 | 3 | 4 | 2 | `run_plugin_command` | `impl WorkspaceWindow` |
| 35–71 | 37 | 2 | 3 | 1 | `open_plugin_command_picker_or_run` | `impl WorkspaceWindow` |
| 362–586 | 225 | 1 | 2 | 3 | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 302–311 | 10 | 1 | 2 | 1 | `record_plugin_fault` | `impl WorkspaceWindow` |
| 313–319 | 7 | 1 | 2 | 1 | `cancel_transform_preview` | `impl WorkspaceWindow` |

<a id="f16-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

10 node(s), 4 resolved edge(s). 195 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 5 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `reload_plugin_catalog` | method | 73–141 | pub(super) | `impl WorkspaceWindow` |
| `cancel_transform_preview` | method | 313–319 | pub(super) | `impl WorkspaceWindow` |
| `apply_transform_preview` | method | 321–360 | — | `impl WorkspaceWindow` |
| `render_plugin_command_picker` | method | 362–586 | pub(super) | `impl WorkspaceWindow` |
| `render_transform_preview` | method | 588–871 | pub(super) | `impl WorkspaceWindow` |

</details>

<a id="f16-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f16-docs"></a>

### Documentation coverage

0 / 11 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| method | 10 | 0 | 0.0% | 0 |
| impl | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 7 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 35–71 | pub(super) | method | `open_plugin_command_picker_or_run` | `impl WorkspaceWindow` |
| 73–141 | pub(super) | method | `reload_plugin_catalog` | `impl WorkspaceWindow` |
| 143–191 | pub(super) | method | `run_plugin_command` | `impl WorkspaceWindow` |
| 193–300 | pub(super) | method | `apply_plugin_result` | `impl WorkspaceWindow` |
| 313–319 | pub(super) | method | `cancel_transform_preview` | `impl WorkspaceWindow` |
| 362–586 | pub(super) | method | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 588–871 | pub(super) | method | `render_transform_preview` | `impl WorkspaceWindow` |

<a id="f16-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 35–71 | pub(super) | method | `open_plugin_command_picker_or_run` | `pub(super) fn open_plugin_command_picker_or_run(&mut self, plugin_id: String, command_id: String, cx: &mut Context<Self…` |
| 73–141 | pub(super) | method | `reload_plugin_catalog` | `pub(super) fn reload_plugin_catalog(&mut self, catalog: PluginCatalog, cx: &mut Context<Self>)` |
| 143–191 | pub(super) | method | `run_plugin_command` | `pub(super) fn run_plugin_command(&mut self, plugin_id: String, command_id: String, cx: &mut Context<Self>)` |
| 193–300 | pub(super) | method | `apply_plugin_result` | `pub(super) fn apply_plugin_result(&mut self, result: PluginRunResult, cx: &mut Context<Self>)` |
| 313–319 | pub(super) | method | `cancel_transform_preview` | `pub(super) fn cancel_transform_preview(&mut self, cx: &mut Context<Self>)` |
| 362–586 | pub(super) | method | `render_plugin_command_picker` | `pub(super) fn render_plugin_command_picker(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |
| 588–871 | pub(super) | method | `render_transform_preview` | `pub(super) fn render_transform_preview(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |

<a id="f16-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f16-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f16-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 17 | 1.9% |
| Comment | 65 | 7.5% |
| Code | 790 | 90.6% |
| Total | 872 | 100% |

- Inside a top-level item (attributes and doc comments included): **870** (99.8%)
- Outside every top-level item: **2** — 2 blank, 0 comment, 0 code

<a id="f16-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`impl WorkspaceWindow::render_transform_preview` is 284 lines** (588–871) with 3 branches. Long and branchy: the body is doing several jobs at once.

2. **`impl WorkspaceWindow::render_plugin_command_picker` is 225 lines** (362–586) with 1 branches. Long and branchy: the body is doing several jobs at once.

3. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

4. **7 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f16-docs)

5. **1 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f16-index"></a>

### Index A–Z

Every item, alphabetically. 16 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! A feature slice of `impl WorkspaceWindow`, moved out of…`` | module attr | 1–1 | 1 | — | — |
| `//! The methods are moved verbatim. Inherent methods resolv…` | module attr | 3–3 | 1 | — | — |
| ``//! `mod.rs` is still callable from here; only what the par…`` | module attr | 4–4 | 1 | — | — |
| `apply_plugin_result` | method | 193–300 | 108 | pub(super) | `impl WorkspaceWindow` |
| `apply_transform_preview` | method | 321–360 | 40 | — | `impl WorkspaceWindow` |
| `cancel_transform_preview` | method | 313–319 | 7 | pub(super) | `impl WorkspaceWindow` |
| `impl WorkspaceWindow` | impl | 8–872 | 865 | — | — |
| `open_plugin_command_picker_or_run` | method | 35–71 | 37 | pub(super) | `impl WorkspaceWindow` |
| `plugin_transform_preflight` | method | 9–33 | 25 | — | `impl WorkspaceWindow` |
| `record_plugin_fault` | method | 302–311 | 10 | — | `impl WorkspaceWindow` |
| `reload_plugin_catalog` | method | 73–141 | 69 | pub(super) | `impl WorkspaceWindow` |
| `render_plugin_command_picker` | method | 362–586 | 225 | pub(super) | `impl WorkspaceWindow` |
| `render_transform_preview` | method | 588–871 | 284 | pub(super) | `impl WorkspaceWindow` |
| `run_plugin_command` | method | 143–191 | 49 | pub(super) | `impl WorkspaceWindow` |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f16-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/plugins.rs` -o `crates/app/src/ui/window/plugins.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f17"></a>

## File 18 — `crates/app/src/ui/window/read_aloud.rs`

<a id="f17-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 2753 |
| Bytes | 120162 (117.3 KiB) |
| Top-level items | 6 |
| Items (nested included) | 83 |
| Functions & methods | 76 |
| Free functions | 0 — 0 top-level, 0 declared inside a body |
| Impl blocks | 1 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 16 / 78 (20.5%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 2 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 2746 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 8–2753 | 2746 | 99.7% | 76 items |

<a id="f17-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| method | 76 | 2669 | 96.9% |
| impl | 1 | 2746 | 99.7% |
| const | 1 | 1 | 0.0% |
| use | 1 | 1 | 0.0% |
| module attr | 4 | 4 | 0.1% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 76 — `&self` 24, `&mut self` 52, `self` 0, no receiver 0, `async` 0
- **Visibility**: 0 `pub`, 31 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 52 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 16 / 78 (20.5%) of documentable items

<a id="f17-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! A feature slice of `impl WorkspaceWindow`, moved out of `wi… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! The methods are moved verbatim. Inherent methods resolve by… 
     4–4            1  module attr   —            //! `mod.rs` is still callable from here; only what the parent…  
     6–6            1  use           —            super::*                                                         
     8–2753      2746  impl          —            impl WorkspaceWindow                                             → [impl](#f17-at-8)
```

<a id="f17-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl WorkspaceWindow`](#f17-at-8) | impl | 8–2753 | 2746 | 99.7% | 76 | 76 |

<a id="f17-at-8"></a>

#### `impl WorkspaceWindow` — lines 8–2753 · 2746 lines · 76 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 9–30 | 22 | — | &self | 0 | 1 | `plugin_tts_backend` | — |
| 32–45 | 14 | pub(super) | &self | 1 | 2 | `read_aloud_backend_from_settings` | — |
| 47–71 | 25 | pub(super) | &mut self | 1 | 1 | `select_read_aloud_provider` | — |
| 73–98 | 26 | — | &mut self | 2 | 2 | `cycle_read_aloud_provider` | — |
| 100–115 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_voice` | — |
| 117–132 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_model` | — |
| 134–139 | 6 | — | &mut self | 0 | 0 | `adjust_read_aloud_speed` | — |
| 141–154 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_style` | — |
| 156–169 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_request_mode` | — |
| 171–182 | 12 | — | &mut self | 0 | 0 | `adjust_read_aloud_chunk_target` | — |
| 184–194 | 11 | — | &mut self | 1 | 1 | `start_read_aloud_from_ui` | Start or resume without turning an already playing session into Pause. The central launch |
| 196–219 | 24 | — | &mut self | 1 | 1 | `set_read_aloud_follow` | — |
| 221–240 | 20 | pub(super) | &mut self | 1 | 1 | `disable_read_aloud_follow_for_manual_scroll` | — |
| 242–284 | 43 | pub(super) | &mut self | 3 | 1 | `disable_read_aloud_follow_for_manual_caret` | A caret the user moved by hand ends follow, exactly like a manual scroll does. |
| 286–298 | 13 | pub(super) | &self | 0 | 0 | `read_aloud_elapsed_in_chunk` | Audible time already spent inside the chunk being spoken. |
| 300–305 | 6 | — | &self | 0 | 1 | `read_aloud_running_anchor` | The still-growing part of the in-chunk position, or `None` while the session is paused. |
| 307–315 | 9 | pub(super) | &mut self | 0 | 0 | `pause_read_aloud_clock` | Freeze the in-chunk clock at the moment the user pauses. |
| 317–328 | 12 | — | &mut self | 0 | 0 | `reset_read_aloud_clock` | Drop the in-chunk position. Chunk transitions, completion, stop, seeks **and a resume** all |
| 330–375 | 46 | — | &self | 3 | 1 | `estimate_read_aloud_offset` | The source offset Read Aloud is most likely speaking right now. |
| 377–389 | 13 | pub(super) | &mut self | 1 | 1 | `update_read_aloud_offset` | Refresh the cached estimate and report whether the highlighted *offset* changed. |
| 391–396 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_panel` | — |
| 398–402 | 5 | — | &mut self | 0 | 0 | `toggle_read_aloud_panel` | — |
| 404–413 | 10 | — | &mut self | 0 | 0 | `close_read_aloud_panel` | — |
| 415–421 | 7 | — | &mut self | 0 | 0 | `minimize_read_aloud_panel` | — |
| 423–433 | 11 | — | &mut self | 1 | 1 | `jump_to_current_read_aloud_chunk` | — |
| 435–440 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_settings` | — |
| 442–445 | 4 | — | &mut self | 0 | 0 | `close_read_aloud_settings` | — |
| 447–472 | 26 | pub(super) | &mut self | 2 | 1 | `configure_read_aloud_plugin` | — |
| 474–491 | 18 | — | &self | 8 | 3 | `read_aloud_status_label` | — |
| 493–561 | 69 | — | &self | 18 | 4 | `read_aloud_buffer_debug_line` | — |
| 563–572 | 10 | — | &self | 1 | 1 | `read_aloud_buffer_state_color` | — |
| 574–583 | 10 | — | &self | 6 | 1 | `read_aloud_segment_state_color` | — |
| 585–613 | 29 | — | &self | 16 | 2 | `read_aloud_timeline_bucket_color` | — |
| 615–665 | 51 | — | &self | 8 | 4 | `read_aloud_recording_debug_line` | — |
| 667–684 | 18 | — | &mut self | 1 | 2 | `start_read_aloud_plan` | — |
| 686–712 | 27 | — | &mut self | 5 | 3 | `approve_pending_tts_consent` | — |
| 714–717 | 4 | — | &mut self | 0 | 0 | `cancel_pending_tts_consent` | — |
| 719–765 | 47 | pub(super) | &mut self | 2 | 1 | `ensure_current_read_aloud_visible` | — |
| 767–783 | 17 | pub(super) | &self | 0 | 1 | `read_aloud_targets_active_document` | Whether Read Aloud is engaged on the note on screen. |
| 785–798 | 14 | — | &self | 0 | 0 | `read_aloud_is_audible` | Whether the voice is coming out of the speakers right now. |
| 800–817 | 18 | pub(super) | &self | 0 | 0 | `read_aloud_session_active` | Whether a Read Aloud session is live at all, on any note. |
| 819–848 | 30 | — | &mut self | 1 | 2 | `follow_read_aloud_position` | Go to the position the voice is reading, opening the spoken note if it is not on screen. |
| 850–878 | 29 | pub(super) | &mut self | 3 | 2 | `reveal_read_aloud_file` | Put the reader in front of a note Read Aloud is speaking, without destroying a tab. |
| 880–892 | 13 | — | &mut self | 0 | 1 | `queue_read_aloud_window` | — |
| 894–918 | 25 | pub(super) | &mut self | 2 | 3 | `prefetch_read_aloud_following` | — |
| 920–975 | 56 | — | &mut self | 7 | 3 | `dispatch_read_aloud_segment` | — |
| 977–1054 | 78 | pub(super) | &mut self | 12 | 4 | `toggle_read_aloud` | — |
| 1056–1100 | 45 | — | &self | 3 | 2 | `build_read_aloud_recording_request` | — |
| 1102–1107 | 6 | — | &mut self | 0 | 0 | `start_read_aloud_render_job` | — |
| 1109–1118 | 10 | pub(super) | &mut self | 3 | 3 | `start_next_read_aloud_render` | — |
| 1120–1132 | 13 | — | &mut self | 1 | 1 | `enqueue_read_aloud_recording` | — |
| 1134–1137 | 4 | — | &self | 0 | 0 | `read_aloud_render_count` | — |
| 1139–1168 | 30 | — | &self | 4 | 1 | `read_aloud_render_queue_lines` | — |
| 1170–1227 | 58 | — | &mut self | 7 | 2 | `toggle_read_aloud_recording` | — |
| 1229–1247 | 19 | — | &mut self | 0 | 1 | `cancel_read_aloud_render` | Stop the active render-to-file job. |
| 1249–1258 | 10 | — | &mut self | 1 | 2 | `clear_read_aloud_render_queue` | — |
| 1260–1280 | 21 | — | &mut self | 2 | 1 | `seek_read_aloud_to` | — |
| 1282–1321 | 40 | pub(super) | &mut self | 4 | 5 | `move_read_aloud` | — |
| 1323–1330 | 8 | pub(super) | &mut self | 0 | 0 | `stop_read_aloud` | — |
| 1332–1368 | 37 | — | &mut self | 2 | 2 | `refresh_read_aloud_after_document_change` | — |
| 1370–1394 | 25 | pub(super) | &self | 0 | 1 | `read_aloud_highlights` | Whether the editor should paint the Read Aloud highlight for `document_id` at `revision`. |
| 1396–1413 | 18 | — | &mut self | 1 | 1 | `keep_read_aloud_plan_after_document_change` | — |
| 1415–1418 | 4 | — | &mut self | 0 | 0 | `stop_read_aloud_after_document_change` | — |
| 1420–1427 | 8 | pub(super) | &mut self | 0 | 0 | `on_toggle_read_aloud` | — |
| 1429–1436 | 8 | pub(super) | &mut self | 0 | 0 | `on_read_aloud_previous` | — |
| 1438–1445 | 8 | pub(super) | &mut self | 0 | 0 | `on_read_aloud_next` | — |
| 1447–1454 | 8 | pub(super) | &mut self | 0 | 0 | `on_read_aloud_previous_paragraph` | — |
| 1456–1463 | 8 | pub(super) | &mut self | 0 | 0 | `on_read_aloud_next_paragraph` | — |
| 1465–1472 | 8 | pub(super) | &mut self | 0 | 0 | `on_stop_read_aloud` | — |
| 1474–1481 | 8 | pub(super) | &mut self | 0 | 0 | `on_toggle_read_aloud_follow` | — |
| 1483–1500 | 18 | pub(super) | &self | 0 | 1 | `rail_read_aloud_button` | — |
| 1502–1851 | 350 | pub(super) | &self | 12 | 3 | `render_read_aloud_sidebar` | — |
| 1853–2494 | 642 | pub(super) | &self | 23 | 6 | `render_read_aloud_launch_panel` | — |
| 2496–2594 | 99 | pub(super) | &self | 2 | 2 | `render_tts_consent_overlay` | — |
| 2596–2688 | 93 | pub(super) | &self | 0 | 3 | `render_read_aloud_document_change_prompt` | — |
| 2690–2752 | 63 | pub(super) | &self | 2 | 4 | `status_read_aloud_button` | The speaker the bottom bar shows while Read Aloud has a live player. |

<a id="f17-traits"></a>

### Traits

_No trait definitions._

<a id="f17-fns"></a>

### Free functions

_No free functions._

<a id="f17-types"></a>

### Types

_No type definitions._

<a id="f17-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f17-mods"></a>

### Modules

_No modules._

<a id="f17-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 2023–2023 | — | const | `READ_ALOUD_TIMELINE_BUCKETS` | `const READ_ALOUD_TIMELINE_BUCKETS: usize` | — |

<a id="f17-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f17-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1853–2494 | 642 | pub(super) | &self | 23 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 1502–1851 | 350 | pub(super) | &self | 12 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 2496–2594 | 99 | pub(super) | &self | 2 | 2 | `render_tts_consent_overlay` | `impl WorkspaceWindow` |
| 2596–2688 | 93 | pub(super) | &self | 0 | 3 | `render_read_aloud_document_change_prompt` | `impl WorkspaceWindow` |
| 977–1054 | 78 | pub(super) | &mut self | 12 | 4 | `toggle_read_aloud` | `impl WorkspaceWindow` |
| 493–561 | 69 | — | &self | 18 | 4 | `read_aloud_buffer_debug_line` | `impl WorkspaceWindow` |
| 2690–2752 | 63 | pub(super) | &self | 2 | 4 | `status_read_aloud_button` | `impl WorkspaceWindow` |
| 1170–1227 | 58 | — | &mut self | 7 | 2 | `toggle_read_aloud_recording` | `impl WorkspaceWindow` |
| 920–975 | 56 | — | &mut self | 7 | 3 | `dispatch_read_aloud_segment` | `impl WorkspaceWindow` |
| 615–665 | 51 | — | &self | 8 | 4 | `read_aloud_recording_debug_line` | `impl WorkspaceWindow` |
| 719–765 | 47 | pub(super) | &mut self | 2 | 1 | `ensure_current_read_aloud_visible` | `impl WorkspaceWindow` |
| 330–375 | 46 | — | &self | 3 | 1 | `estimate_read_aloud_offset` | `impl WorkspaceWindow` |
| 1056–1100 | 45 | — | &self | 3 | 2 | `build_read_aloud_recording_request` | `impl WorkspaceWindow` |
| 242–284 | 43 | pub(super) | &mut self | 3 | 1 | `disable_read_aloud_follow_for_manual_caret` | `impl WorkspaceWindow` |
| 1282–1321 | 40 | pub(super) | &mut self | 4 | 5 | `move_read_aloud` | `impl WorkspaceWindow` |
| 1332–1368 | 37 | — | &mut self | 2 | 2 | `refresh_read_aloud_after_document_change` | `impl WorkspaceWindow` |
| 819–848 | 30 | — | &mut self | 1 | 2 | `follow_read_aloud_position` | `impl WorkspaceWindow` |
| 1139–1168 | 30 | — | &self | 4 | 1 | `read_aloud_render_queue_lines` | `impl WorkspaceWindow` |
| 585–613 | 29 | — | &self | 16 | 2 | `read_aloud_timeline_bucket_color` | `impl WorkspaceWindow` |
| 850–878 | 29 | pub(super) | &mut self | 3 | 2 | `reveal_read_aloud_file` | `impl WorkspaceWindow` |
| 686–712 | 27 | — | &mut self | 5 | 3 | `approve_pending_tts_consent` | `impl WorkspaceWindow` |
| 73–98 | 26 | — | &mut self | 2 | 2 | `cycle_read_aloud_provider` | `impl WorkspaceWindow` |
| 447–472 | 26 | pub(super) | &mut self | 2 | 1 | `configure_read_aloud_plugin` | `impl WorkspaceWindow` |
| 47–71 | 25 | pub(super) | &mut self | 1 | 1 | `select_read_aloud_provider` | `impl WorkspaceWindow` |
| 894–918 | 25 | pub(super) | &mut self | 2 | 3 | `prefetch_read_aloud_following` | `impl WorkspaceWindow` |
| 1370–1394 | 25 | pub(super) | &self | 0 | 1 | `read_aloud_highlights` | `impl WorkspaceWindow` |
| 196–219 | 24 | — | &mut self | 1 | 1 | `set_read_aloud_follow` | `impl WorkspaceWindow` |
| 9–30 | 22 | — | &self | 0 | 1 | `plugin_tts_backend` | `impl WorkspaceWindow` |
| 1260–1280 | 21 | — | &mut self | 2 | 1 | `seek_read_aloud_to` | `impl WorkspaceWindow` |
| 221–240 | 20 | pub(super) | &mut self | 1 | 1 | `disable_read_aloud_follow_for_manual_scroll` | `impl WorkspaceWindow` |
| 1229–1247 | 19 | — | &mut self | 0 | 1 | `cancel_read_aloud_render` | `impl WorkspaceWindow` |
| 474–491 | 18 | — | &self | 8 | 3 | `read_aloud_status_label` | `impl WorkspaceWindow` |
| 667–684 | 18 | — | &mut self | 1 | 2 | `start_read_aloud_plan` | `impl WorkspaceWindow` |
| 800–817 | 18 | pub(super) | &self | 0 | 0 | `read_aloud_session_active` | `impl WorkspaceWindow` |
| 1396–1413 | 18 | — | &mut self | 1 | 1 | `keep_read_aloud_plan_after_document_change` | `impl WorkspaceWindow` |
| 1483–1500 | 18 | pub(super) | &self | 0 | 1 | `rail_read_aloud_button` | `impl WorkspaceWindow` |
| 767–783 | 17 | pub(super) | &self | 0 | 1 | `read_aloud_targets_active_document` | `impl WorkspaceWindow` |
| 100–115 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_voice` | `impl WorkspaceWindow` |
| 117–132 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_model` | `impl WorkspaceWindow` |
| 32–45 | 14 | pub(super) | &self | 1 | 2 | `read_aloud_backend_from_settings` | `impl WorkspaceWindow` |

_Showing 40 of 76 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 1853–2494 | 642 | 6 | 23 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 1282–1321 | 40 | 5 | 4 | `move_read_aloud` | `impl WorkspaceWindow` |
| 977–1054 | 78 | 4 | 12 | `toggle_read_aloud` | `impl WorkspaceWindow` |
| 493–561 | 69 | 4 | 18 | `read_aloud_buffer_debug_line` | `impl WorkspaceWindow` |
| 2690–2752 | 63 | 4 | 2 | `status_read_aloud_button` | `impl WorkspaceWindow` |
| 615–665 | 51 | 4 | 8 | `read_aloud_recording_debug_line` | `impl WorkspaceWindow` |
| 1502–1851 | 350 | 3 | 12 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 2596–2688 | 93 | 3 | 0 | `render_read_aloud_document_change_prompt` | `impl WorkspaceWindow` |
| 920–975 | 56 | 3 | 7 | `dispatch_read_aloud_segment` | `impl WorkspaceWindow` |
| 686–712 | 27 | 3 | 5 | `approve_pending_tts_consent` | `impl WorkspaceWindow` |
| 894–918 | 25 | 3 | 2 | `prefetch_read_aloud_following` | `impl WorkspaceWindow` |
| 474–491 | 18 | 3 | 8 | `read_aloud_status_label` | `impl WorkspaceWindow` |
| 1109–1118 | 10 | 3 | 3 | `start_next_read_aloud_render` | `impl WorkspaceWindow` |
| 2496–2594 | 99 | 2 | 2 | `render_tts_consent_overlay` | `impl WorkspaceWindow` |
| 1170–1227 | 58 | 2 | 7 | `toggle_read_aloud_recording` | `impl WorkspaceWindow` |
| 1056–1100 | 45 | 2 | 3 | `build_read_aloud_recording_request` | `impl WorkspaceWindow` |
| 1332–1368 | 37 | 2 | 2 | `refresh_read_aloud_after_document_change` | `impl WorkspaceWindow` |
| 819–848 | 30 | 2 | 1 | `follow_read_aloud_position` | `impl WorkspaceWindow` |
| 585–613 | 29 | 2 | 16 | `read_aloud_timeline_bucket_color` | `impl WorkspaceWindow` |
| 850–878 | 29 | 2 | 3 | `reveal_read_aloud_file` | `impl WorkspaceWindow` |
| 73–98 | 26 | 2 | 2 | `cycle_read_aloud_provider` | `impl WorkspaceWindow` |
| 667–684 | 18 | 2 | 1 | `start_read_aloud_plan` | `impl WorkspaceWindow` |
| 32–45 | 14 | 2 | 1 | `read_aloud_backend_from_settings` | `impl WorkspaceWindow` |
| 1249–1258 | 10 | 2 | 1 | `clear_read_aloud_render_queue` | `impl WorkspaceWindow` |
| 719–765 | 47 | 1 | 2 | `ensure_current_read_aloud_visible` | `impl WorkspaceWindow` |
| 330–375 | 46 | 1 | 3 | `estimate_read_aloud_offset` | `impl WorkspaceWindow` |
| 242–284 | 43 | 1 | 3 | `disable_read_aloud_follow_for_manual_caret` | `impl WorkspaceWindow` |
| 1139–1168 | 30 | 1 | 4 | `read_aloud_render_queue_lines` | `impl WorkspaceWindow` |
| 447–472 | 26 | 1 | 2 | `configure_read_aloud_plugin` | `impl WorkspaceWindow` |
| 47–71 | 25 | 1 | 1 | `select_read_aloud_provider` | `impl WorkspaceWindow` |
| 1370–1394 | 25 | 1 | 0 | `read_aloud_highlights` | `impl WorkspaceWindow` |
| 196–219 | 24 | 1 | 1 | `set_read_aloud_follow` | `impl WorkspaceWindow` |
| 9–30 | 22 | 1 | 0 | `plugin_tts_backend` | `impl WorkspaceWindow` |
| 1260–1280 | 21 | 1 | 2 | `seek_read_aloud_to` | `impl WorkspaceWindow` |
| 221–240 | 20 | 1 | 1 | `disable_read_aloud_follow_for_manual_scroll` | `impl WorkspaceWindow` |
| 1229–1247 | 19 | 1 | 0 | `cancel_read_aloud_render` | `impl WorkspaceWindow` |
| 1396–1413 | 18 | 1 | 1 | `keep_read_aloud_plan_after_document_change` | `impl WorkspaceWindow` |
| 1483–1500 | 18 | 1 | 0 | `rail_read_aloud_button` | `impl WorkspaceWindow` |
| 767–783 | 17 | 1 | 0 | `read_aloud_targets_active_document` | `impl WorkspaceWindow` |
| 100–115 | 16 | 1 | 1 | `cycle_read_aloud_voice` | `impl WorkspaceWindow` |

_Showing 40 of 76 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 1853–2494 | 642 | 23 | 24 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 493–561 | 69 | 18 | 19 | 4 | `read_aloud_buffer_debug_line` | `impl WorkspaceWindow` |
| 585–613 | 29 | 16 | 17 | 2 | `read_aloud_timeline_bucket_color` | `impl WorkspaceWindow` |
| 1502–1851 | 350 | 12 | 13 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 977–1054 | 78 | 12 | 13 | 4 | `toggle_read_aloud` | `impl WorkspaceWindow` |
| 615–665 | 51 | 8 | 9 | 4 | `read_aloud_recording_debug_line` | `impl WorkspaceWindow` |
| 474–491 | 18 | 8 | 9 | 3 | `read_aloud_status_label` | `impl WorkspaceWindow` |
| 1170–1227 | 58 | 7 | 8 | 2 | `toggle_read_aloud_recording` | `impl WorkspaceWindow` |
| 920–975 | 56 | 7 | 8 | 3 | `dispatch_read_aloud_segment` | `impl WorkspaceWindow` |
| 574–583 | 10 | 6 | 7 | 1 | `read_aloud_segment_state_color` | `impl WorkspaceWindow` |
| 686–712 | 27 | 5 | 6 | 3 | `approve_pending_tts_consent` | `impl WorkspaceWindow` |
| 1282–1321 | 40 | 4 | 5 | 5 | `move_read_aloud` | `impl WorkspaceWindow` |
| 1139–1168 | 30 | 4 | 5 | 1 | `read_aloud_render_queue_lines` | `impl WorkspaceWindow` |
| 330–375 | 46 | 3 | 4 | 1 | `estimate_read_aloud_offset` | `impl WorkspaceWindow` |
| 1056–1100 | 45 | 3 | 4 | 2 | `build_read_aloud_recording_request` | `impl WorkspaceWindow` |
| 242–284 | 43 | 3 | 4 | 1 | `disable_read_aloud_follow_for_manual_caret` | `impl WorkspaceWindow` |
| 850–878 | 29 | 3 | 4 | 2 | `reveal_read_aloud_file` | `impl WorkspaceWindow` |
| 1109–1118 | 10 | 3 | 4 | 3 | `start_next_read_aloud_render` | `impl WorkspaceWindow` |
| 2496–2594 | 99 | 2 | 3 | 2 | `render_tts_consent_overlay` | `impl WorkspaceWindow` |
| 2690–2752 | 63 | 2 | 3 | 4 | `status_read_aloud_button` | `impl WorkspaceWindow` |
| 719–765 | 47 | 2 | 3 | 1 | `ensure_current_read_aloud_visible` | `impl WorkspaceWindow` |
| 1332–1368 | 37 | 2 | 3 | 2 | `refresh_read_aloud_after_document_change` | `impl WorkspaceWindow` |
| 73–98 | 26 | 2 | 3 | 2 | `cycle_read_aloud_provider` | `impl WorkspaceWindow` |
| 447–472 | 26 | 2 | 3 | 1 | `configure_read_aloud_plugin` | `impl WorkspaceWindow` |
| 894–918 | 25 | 2 | 3 | 3 | `prefetch_read_aloud_following` | `impl WorkspaceWindow` |
| 1260–1280 | 21 | 2 | 3 | 1 | `seek_read_aloud_to` | `impl WorkspaceWindow` |
| 819–848 | 30 | 1 | 2 | 2 | `follow_read_aloud_position` | `impl WorkspaceWindow` |
| 47–71 | 25 | 1 | 2 | 1 | `select_read_aloud_provider` | `impl WorkspaceWindow` |
| 196–219 | 24 | 1 | 2 | 1 | `set_read_aloud_follow` | `impl WorkspaceWindow` |
| 221–240 | 20 | 1 | 2 | 1 | `disable_read_aloud_follow_for_manual_scroll` | `impl WorkspaceWindow` |
| 667–684 | 18 | 1 | 2 | 2 | `start_read_aloud_plan` | `impl WorkspaceWindow` |
| 1396–1413 | 18 | 1 | 2 | 1 | `keep_read_aloud_plan_after_document_change` | `impl WorkspaceWindow` |
| 100–115 | 16 | 1 | 2 | 1 | `cycle_read_aloud_voice` | `impl WorkspaceWindow` |
| 117–132 | 16 | 1 | 2 | 1 | `cycle_read_aloud_model` | `impl WorkspaceWindow` |
| 32–45 | 14 | 1 | 2 | 2 | `read_aloud_backend_from_settings` | `impl WorkspaceWindow` |
| 141–154 | 14 | 1 | 2 | 1 | `cycle_read_aloud_style` | `impl WorkspaceWindow` |
| 156–169 | 14 | 1 | 2 | 1 | `cycle_read_aloud_request_mode` | `impl WorkspaceWindow` |
| 377–389 | 13 | 1 | 2 | 1 | `update_read_aloud_offset` | `impl WorkspaceWindow` |
| 1120–1132 | 13 | 1 | 2 | 1 | `enqueue_read_aloud_recording` | `impl WorkspaceWindow` |
| 184–194 | 11 | 1 | 2 | 1 | `start_read_aloud_from_ui` | `impl WorkspaceWindow` |

_Showing 40 of 76 — raise `--max-rows` for the rest._

<a id="f17-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

76 node(s), 73 resolved edge(s). 508 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `reset_read_aloud_clock` | 317 | method | 7 | `close_read_aloud_panel`, `start_read_aloud_plan`, `toggle_read_aloud`, `seek_read_aloud_to`, `stop_read_aloud` |
| `stop_read_aloud` | 1323 | method | 7 | `cycle_read_aloud_provider`, `cycle_read_aloud_style`, `cycle_read_aloud_request_mode`, `configure_read_aloud_plugin`, `refresh_read_aloud_after_document_change` |
| `read_aloud_backend_from_settings` | 32 | method | 6 | `cycle_read_aloud_voice`, `cycle_read_aloud_model`, `toggle_read_aloud`, `toggle_read_aloud_recording`, `render_read_aloud_sidebar` |
| `ensure_current_read_aloud_visible` | 719 | method | 4 | `set_read_aloud_follow`, `jump_to_current_read_aloud_chunk`, `follow_read_aloud_position`, `seek_read_aloud_to` |
| `move_read_aloud` | 1282 | method | 4 | `on_read_aloud_previous`, `on_read_aloud_next`, `on_read_aloud_previous_paragraph`, `on_read_aloud_next_paragraph` |
| `open_read_aloud_panel` | 391 | method | 3 | `toggle_read_aloud_panel`, `toggle_read_aloud`, `toggle_read_aloud_recording` |
| `start_read_aloud_plan` | 667 | method | 3 | `approve_pending_tts_consent`, `toggle_read_aloud`, `refresh_read_aloud_after_document_change` |
| `queue_read_aloud_window` | 880 | method | 3 | `start_read_aloud_plan`, `toggle_read_aloud`, `seek_read_aloud_to` |

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 15 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `adjust_read_aloud_speed` | method | 134–139 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_chunk_target` | method | 171–182 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_scroll` | method | 221–240 | pub(super) | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_caret` | method | 242–284 | pub(super) | `impl WorkspaceWindow` |
| `minimize_read_aloud_panel` | method | 415–421 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 442–445 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 714–717 | — | `impl WorkspaceWindow` |
| `read_aloud_targets_active_document` | method | 767–783 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_session_active` | method | 800–817 | pub(super) | `impl WorkspaceWindow` |
| `reveal_read_aloud_file` | method | 850–878 | pub(super) | `impl WorkspaceWindow` |
| `clear_read_aloud_render_queue` | method | 1249–1258 | — | `impl WorkspaceWindow` |
| `read_aloud_highlights` | method | 1370–1394 | pub(super) | `impl WorkspaceWindow` |
| `rail_read_aloud_button` | method | 1483–1500 | pub(super) | `impl WorkspaceWindow` |
| `render_tts_consent_overlay` | method | 2496–2594 | pub(super) | `impl WorkspaceWindow` |
| `render_read_aloud_document_change_prompt` | method | 2596–2688 | pub(super) | `impl WorkspaceWindow` |

</details>

<a id="f17-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 59 | 9–2494 | 2187 | 79.4% | `plugin_tts_backend`, `read_aloud_backend_from_settings`, `select_read_aloud_provider`, `cycle_read_aloud_provider` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 59 items**

- `plugin_tts_backend` — 9–30
- `read_aloud_backend_from_settings` — 32–45
- `select_read_aloud_provider` — 47–71
- `cycle_read_aloud_provider` — 73–98
- `cycle_read_aloud_voice` — 100–115
- `cycle_read_aloud_model` — 117–132
- `cycle_read_aloud_style` — 141–154
- `cycle_read_aloud_request_mode` — 156–169
- `start_read_aloud_from_ui` — 184–194
- `set_read_aloud_follow` — 196–219
- `read_aloud_elapsed_in_chunk` — 286–298
- `read_aloud_running_anchor` — 300–305
- `pause_read_aloud_clock` — 307–315
- `reset_read_aloud_clock` — 317–328
- `estimate_read_aloud_offset` — 330–375
- `update_read_aloud_offset` — 377–389
- `open_read_aloud_panel` — 391–396
- `toggle_read_aloud_panel` — 398–402
- `close_read_aloud_panel` — 404–413
- `jump_to_current_read_aloud_chunk` — 423–433
- `open_read_aloud_settings` — 435–440
- `configure_read_aloud_plugin` — 447–472
- `read_aloud_status_label` — 474–491
- `read_aloud_buffer_debug_line` — 493–561
- `read_aloud_buffer_state_color` — 563–572
- `read_aloud_segment_state_color` — 574–583
- `read_aloud_timeline_bucket_color` — 585–613
- `read_aloud_recording_debug_line` — 615–665
- `start_read_aloud_plan` — 667–684
- `approve_pending_tts_consent` — 686–712
- `ensure_current_read_aloud_visible` — 719–765
- `follow_read_aloud_position` — 819–848
- `queue_read_aloud_window` — 880–892
- `prefetch_read_aloud_following` — 894–918
- `dispatch_read_aloud_segment` — 920–975
- `toggle_read_aloud` — 977–1054
- `build_read_aloud_recording_request` — 1056–1100
- `start_read_aloud_render_job` — 1102–1107
- `start_next_read_aloud_render` — 1109–1118
- `enqueue_read_aloud_recording` — 1120–1132
- `read_aloud_render_count` — 1134–1137
- `read_aloud_render_queue_lines` — 1139–1168
- `toggle_read_aloud_recording` — 1170–1227
- `cancel_read_aloud_render` — 1229–1247
- `seek_read_aloud_to` — 1260–1280
- `move_read_aloud` — 1282–1321
- `stop_read_aloud` — 1323–1330
- `refresh_read_aloud_after_document_change` — 1332–1368
- `keep_read_aloud_plan_after_document_change` — 1396–1413
- `stop_read_aloud_after_document_change` — 1415–1418
- `on_toggle_read_aloud` — 1420–1427
- `on_read_aloud_previous` — 1429–1436
- `on_read_aloud_next` — 1438–1445
- `on_read_aloud_previous_paragraph` — 1447–1454
- `on_read_aloud_next_paragraph` — 1456–1463
- `on_stop_read_aloud` — 1465–1472
- `on_toggle_read_aloud_follow` — 1474–1481
- `render_read_aloud_sidebar` — 1502–1851
- `render_read_aloud_launch_panel` — 1853–2494

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 4 | 1184 | 44.4% | 1502–2688 |
| `read_…` | 15 | 328 | 12.3% | 32–1394 |
| `toggle_…` | 3 | 141 | 5.3% | 398–1227 |
| `cycle_…` | 5 | 86 | 3.2% | 73–169 |
| `disable_…` | 2 | 63 | 2.4% | 221–284 |
| `status_…` | 1 | 63 | 2.4% | 2690–2752 |
| `dispatch_…` | 1 | 56 | 2.1% | 920–975 |
| `on_…` | 7 | 56 | 2.1% | 1420–1481 |
| `ensure_…` | 1 | 47 | 1.8% | 719–765 |
| `estimate_…` | 1 | 46 | 1.7% | 330–375 |
| `build_…` | 1 | 45 | 1.7% | 1056–1100 |
| `start_…` | 4 | 45 | 1.7% | 184–1118 |
| `move_…` | 1 | 40 | 1.5% | 1282–1321 |
| `refresh_…` | 1 | 37 | 1.4% | 1332–1368 |
| `follow_…` | 1 | 30 | 1.1% | 819–848 |
| `reveal_…` | 1 | 29 | 1.1% | 850–878 |
| `approve_…` | 1 | 27 | 1.0% | 686–712 |
| `configure_…` | 1 | 26 | 1.0% | 447–472 |
| `prefetch_…` | 1 | 25 | 0.9% | 894–918 |
| `select_…` | 1 | 25 | 0.9% | 47–71 |
| `set_…` | 1 | 24 | 0.9% | 196–219 |
| `cancel_…` | 2 | 23 | 0.9% | 714–1247 |
| `plugin_…` | 1 | 22 | 0.8% | 9–30 |
| `seek_…` | 1 | 21 | 0.8% | 1260–1280 |
| `adjust_…` | 2 | 18 | 0.7% | 134–182 |
| `keep_…` | 1 | 18 | 0.7% | 1396–1413 |
| `rail_…` | 1 | 18 | 0.7% | 1483–1500 |
| `close_…` | 2 | 14 | 0.5% | 404–445 |
| `enqueue_…` | 1 | 13 | 0.5% | 1120–1132 |
| `queue_…` | 1 | 13 | 0.5% | 880–892 |
| `update_…` | 1 | 13 | 0.5% | 377–389 |
| `open_…` | 2 | 12 | 0.4% | 391–440 |
| `reset_…` | 1 | 12 | 0.4% | 317–328 |
| `stop_…` | 2 | 12 | 0.4% | 1323–1418 |
| `jump_…` | 1 | 11 | 0.4% | 423–433 |
| `clear_…` | 1 | 10 | 0.4% | 1249–1258 |
| `pause_…` | 1 | 9 | 0.3% | 307–315 |
| `minimize_…` | 1 | 7 | 0.3% | 415–421 |

<a id="f17-docs"></a>

### Documentation coverage

16 / 78 (20.5%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| method | 76 | 16 | 21.1% | 129 |
| impl | 1 | 0 | 0.0% | 0 |
| const | 1 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 22 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 32–45 | pub(super) | method | `read_aloud_backend_from_settings` | `impl WorkspaceWindow` |
| 47–71 | pub(super) | method | `select_read_aloud_provider` | `impl WorkspaceWindow` |
| 221–240 | pub(super) | method | `disable_read_aloud_follow_for_manual_scroll` | `impl WorkspaceWindow` |
| 447–472 | pub(super) | method | `configure_read_aloud_plugin` | `impl WorkspaceWindow` |
| 719–765 | pub(super) | method | `ensure_current_read_aloud_visible` | `impl WorkspaceWindow` |
| 894–918 | pub(super) | method | `prefetch_read_aloud_following` | `impl WorkspaceWindow` |
| 977–1054 | pub(super) | method | `toggle_read_aloud` | `impl WorkspaceWindow` |
| 1109–1118 | pub(super) | method | `start_next_read_aloud_render` | `impl WorkspaceWindow` |
| 1282–1321 | pub(super) | method | `move_read_aloud` | `impl WorkspaceWindow` |
| 1323–1330 | pub(super) | method | `stop_read_aloud` | `impl WorkspaceWindow` |
| 1420–1427 | pub(super) | method | `on_toggle_read_aloud` | `impl WorkspaceWindow` |
| 1429–1436 | pub(super) | method | `on_read_aloud_previous` | `impl WorkspaceWindow` |
| 1438–1445 | pub(super) | method | `on_read_aloud_next` | `impl WorkspaceWindow` |
| 1447–1454 | pub(super) | method | `on_read_aloud_previous_paragraph` | `impl WorkspaceWindow` |
| 1456–1463 | pub(super) | method | `on_read_aloud_next_paragraph` | `impl WorkspaceWindow` |
| 1465–1472 | pub(super) | method | `on_stop_read_aloud` | `impl WorkspaceWindow` |
| 1474–1481 | pub(super) | method | `on_toggle_read_aloud_follow` | `impl WorkspaceWindow` |
| 1483–1500 | pub(super) | method | `rail_read_aloud_button` | `impl WorkspaceWindow` |
| 1502–1851 | pub(super) | method | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 1853–2494 | pub(super) | method | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 2496–2594 | pub(super) | method | `render_tts_consent_overlay` | `impl WorkspaceWindow` |
| 2596–2688 | pub(super) | method | `render_read_aloud_document_change_prompt` | `impl WorkspaceWindow` |

**Undocumented methods of `impl WorkspaceWindow`** — 60 of 76 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 9–30 | 22 | `plugin_tts_backend` |
| 32–45 | 14 | `read_aloud_backend_from_settings` |
| 47–71 | 25 | `select_read_aloud_provider` |
| 73–98 | 26 | `cycle_read_aloud_provider` |
| 100–115 | 16 | `cycle_read_aloud_voice` |
| 117–132 | 16 | `cycle_read_aloud_model` |
| 134–139 | 6 | `adjust_read_aloud_speed` |
| 141–154 | 14 | `cycle_read_aloud_style` |
| 156–169 | 14 | `cycle_read_aloud_request_mode` |
| 171–182 | 12 | `adjust_read_aloud_chunk_target` |
| 196–219 | 24 | `set_read_aloud_follow` |
| 221–240 | 20 | `disable_read_aloud_follow_for_manual_scroll` |
| 391–396 | 6 | `open_read_aloud_panel` |
| 398–402 | 5 | `toggle_read_aloud_panel` |
| 404–413 | 10 | `close_read_aloud_panel` |
| 415–421 | 7 | `minimize_read_aloud_panel` |
| 423–433 | 11 | `jump_to_current_read_aloud_chunk` |
| 435–440 | 6 | `open_read_aloud_settings` |
| 442–445 | 4 | `close_read_aloud_settings` |
| 447–472 | 26 | `configure_read_aloud_plugin` |
| 474–491 | 18 | `read_aloud_status_label` |
| 493–561 | 69 | `read_aloud_buffer_debug_line` |
| 563–572 | 10 | `read_aloud_buffer_state_color` |
| 574–583 | 10 | `read_aloud_segment_state_color` |
| 585–613 | 29 | `read_aloud_timeline_bucket_color` |
| 615–665 | 51 | `read_aloud_recording_debug_line` |
| 667–684 | 18 | `start_read_aloud_plan` |
| 686–712 | 27 | `approve_pending_tts_consent` |
| 714–717 | 4 | `cancel_pending_tts_consent` |
| 719–765 | 47 | `ensure_current_read_aloud_visible` |
| 880–892 | 13 | `queue_read_aloud_window` |
| 894–918 | 25 | `prefetch_read_aloud_following` |
| 920–975 | 56 | `dispatch_read_aloud_segment` |
| 977–1054 | 78 | `toggle_read_aloud` |
| 1056–1100 | 45 | `build_read_aloud_recording_request` |
| 1102–1107 | 6 | `start_read_aloud_render_job` |
| 1109–1118 | 10 | `start_next_read_aloud_render` |
| 1120–1132 | 13 | `enqueue_read_aloud_recording` |
| 1134–1137 | 4 | `read_aloud_render_count` |
| 1139–1168 | 30 | `read_aloud_render_queue_lines` |

</details>

_Showing 40 of 60 — raise `--max-rows` for the rest._

<a id="f17-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 32–45 | pub(super) | method | `read_aloud_backend_from_settings` | `pub(super) fn read_aloud_backend_from_settings(&self) -> Result<SpeechBackend, String>` |
| 47–71 | pub(super) | method | `select_read_aloud_provider` | `pub(super) fn select_read_aloud_provider(&mut self, plugin_id: &str, provider_id: &str) -> bool` |
| 221–240 | pub(super) | method | `disable_read_aloud_follow_for_manual_scroll` | `pub(super) fn disable_read_aloud_follow_for_manual_scroll(&mut self)` |
| 242–284 | pub(super) | method | `disable_read_aloud_follow_for_manual_caret` | `pub(super) fn disable_read_aloud_follow_for_manual_caret(&mut self) -> bool` |
| 286–298 | pub(super) | method | `read_aloud_elapsed_in_chunk` | `pub(super) fn read_aloud_elapsed_in_chunk(&self) -> Duration` |
| 307–315 | pub(super) | method | `pause_read_aloud_clock` | `pub(super) fn pause_read_aloud_clock(&mut self)` |
| 377–389 | pub(super) | method | `update_read_aloud_offset` | `pub(super) fn update_read_aloud_offset(&mut self) -> bool` |
| 447–472 | pub(super) | method | `configure_read_aloud_plugin` | `pub(super) fn configure_read_aloud_plugin(&mut self, plugin_id: &str, cx: &mut Context<Self>) -> bool` |
| 719–765 | pub(super) | method | `ensure_current_read_aloud_visible` | `pub(super) fn ensure_current_read_aloud_visible(&mut self)` |
| 767–783 | pub(super) | method | `read_aloud_targets_active_document` | `pub(super) fn read_aloud_targets_active_document(&self) -> bool` |
| 800–817 | pub(super) | method | `read_aloud_session_active` | `pub(super) fn read_aloud_session_active(&self) -> bool` |
| 850–878 | pub(super) | method | `reveal_read_aloud_file` | `pub(super) fn reveal_read_aloud_file(&mut self, file_id: FileId)` |
| 894–918 | pub(super) | method | `prefetch_read_aloud_following` | `pub(super) fn prefetch_read_aloud_following(&mut self, generation: u64)` |
| 977–1054 | pub(super) | method | `toggle_read_aloud` | `pub(super) fn toggle_read_aloud(&mut self, cx: &mut Context<Self>)` |
| 1109–1118 | pub(super) | method | `start_next_read_aloud_render` | `pub(super) fn start_next_read_aloud_render(&mut self)` |
| 1282–1321 | pub(super) | method | `move_read_aloud` | `pub(super) fn move_read_aloud(&mut self, delta: isize, paragraph: bool, cx: &mut Context<Self>)` |
| 1323–1330 | pub(super) | method | `stop_read_aloud` | `pub(super) fn stop_read_aloud(&mut self, cx: &mut Context<Self>)` |
| 1370–1394 | pub(super) | method | `read_aloud_highlights` | `pub(super) fn read_aloud_highlights(&self, document_id: DocumentId, revision: Revision) -> bool` |
| 1420–1427 | pub(super) | method | `on_toggle_read_aloud` | `pub(super) fn on_toggle_read_aloud(&mut self, &ToggleReadAloud, &mut Window, cx: &mut Context<Self>)` |
| 1429–1436 | pub(super) | method | `on_read_aloud_previous` | `pub(super) fn on_read_aloud_previous(&mut self, &ReadAloudPrevious, &mut Window, cx: &mut Context<Self>)` |
| 1438–1445 | pub(super) | method | `on_read_aloud_next` | `pub(super) fn on_read_aloud_next(&mut self, &ReadAloudNext, &mut Window, cx: &mut Context<Self>)` |
| 1447–1454 | pub(super) | method | `on_read_aloud_previous_paragraph` | `pub(super) fn on_read_aloud_previous_paragraph(&mut self, &ReadAloudPreviousParagraph, &mut Window, cx: &mut Context<Se…` |
| 1456–1463 | pub(super) | method | `on_read_aloud_next_paragraph` | `pub(super) fn on_read_aloud_next_paragraph(&mut self, &ReadAloudNextParagraph, &mut Window, cx: &mut Context<Self>)` |
| 1465–1472 | pub(super) | method | `on_stop_read_aloud` | `pub(super) fn on_stop_read_aloud(&mut self, &StopReadAloud, &mut Window, cx: &mut Context<Self>)` |
| 1474–1481 | pub(super) | method | `on_toggle_read_aloud_follow` | `pub(super) fn on_toggle_read_aloud_follow(&mut self, &ToggleReadAloudFollow, &mut Window, cx: &mut Context<Self>)` |
| 1483–1500 | pub(super) | method | `rail_read_aloud_button` | `pub(super) fn rail_read_aloud_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |
| 1502–1851 | pub(super) | method | `render_read_aloud_sidebar` | `pub(super) fn render_read_aloud_sidebar(&self, cx: &mut Context<Self>) -> gpui::Div` |
| 1853–2494 | pub(super) | method | `render_read_aloud_launch_panel` | `pub(super) fn render_read_aloud_launch_panel(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div` |
| 2496–2594 | pub(super) | method | `render_tts_consent_overlay` | `pub(super) fn render_tts_consent_overlay(&self, cx: &mut Context<Self>) -> gpui::Div` |
| 2596–2688 | pub(super) | method | `render_read_aloud_document_change_prompt` | `pub(super) fn render_read_aloud_document_change_prompt(&self, cx: &mut Context<Self>) -> gpui::Div` |
| 2690–2752 | pub(super) | method | `status_read_aloud_button` | `pub(super) fn status_read_aloud_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>` |

<a id="f17-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f17-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f17-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 81 | 2.9% |
| Comment | 206 | 7.5% |
| Code | 2466 | 89.6% |
| Total | 2753 | 100% |

- Inside a top-level item (attributes and doc comments included): **2751** (99.9%)
- Outside every top-level item: **2** — 2 blank, 0 comment, 0 code

<a id="f17-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 76 methods over 2746 lines (99.7% of the file) at 8–2753. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 2753 lines, 6 top-level items, 83 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl WorkspaceWindow::render_read_aloud_launch_panel` is 642 lines** (1853–2494) with 23 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_read_aloud_sidebar` is 350 lines** (1502–1851) with 12 branches. Long and branchy: the body is doing several jobs at once.

5. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

6. **22 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f17-docs)

7. **`reset_read_aloud_clock` is called from 7 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

8. **`impl WorkspaceWindow::render_read_aloud_launch_panel` nests 6 deep** (1853–2494). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

9. **Fewer than half of the documentable items are documented** (16 / 78). In a file this size the doc comment is the only thing that survives a move.

10. **6 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f17-index"></a>

### Index A–Z

Every item, alphabetically. 83 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! A feature slice of `impl WorkspaceWindow`, moved out of…`` | module attr | 1–1 | 1 | — | — |
| `//! The methods are moved verbatim. Inherent methods resolv…` | module attr | 3–3 | 1 | — | — |
| ``//! `mod.rs` is still callable from here; only what the par…`` | module attr | 4–4 | 1 | — | — |
| `READ_ALOUD_TIMELINE_BUCKETS` | const | 2023–2023 | 1 | — | `impl WorkspaceWindow::render_read_aloud_launch_panel` |
| `adjust_read_aloud_chunk_target` | method | 171–182 | 12 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_speed` | method | 134–139 | 6 | — | `impl WorkspaceWindow` |
| `approve_pending_tts_consent` | method | 686–712 | 27 | — | `impl WorkspaceWindow` |
| `build_read_aloud_recording_request` | method | 1056–1100 | 45 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 714–717 | 4 | — | `impl WorkspaceWindow` |
| `cancel_read_aloud_render` | method | 1229–1247 | 19 | — | `impl WorkspaceWindow` |
| `clear_read_aloud_render_queue` | method | 1249–1258 | 10 | — | `impl WorkspaceWindow` |
| `close_read_aloud_panel` | method | 404–413 | 10 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 442–445 | 4 | — | `impl WorkspaceWindow` |
| `configure_read_aloud_plugin` | method | 447–472 | 26 | pub(super) | `impl WorkspaceWindow` |
| `cycle_read_aloud_model` | method | 117–132 | 16 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_provider` | method | 73–98 | 26 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_request_mode` | method | 156–169 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_style` | method | 141–154 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_voice` | method | 100–115 | 16 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_caret` | method | 242–284 | 43 | pub(super) | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_scroll` | method | 221–240 | 20 | pub(super) | `impl WorkspaceWindow` |
| `dispatch_read_aloud_segment` | method | 920–975 | 56 | — | `impl WorkspaceWindow` |
| `enqueue_read_aloud_recording` | method | 1120–1132 | 13 | — | `impl WorkspaceWindow` |
| `ensure_current_read_aloud_visible` | method | 719–765 | 47 | pub(super) | `impl WorkspaceWindow` |
| `estimate_read_aloud_offset` | method | 330–375 | 46 | — | `impl WorkspaceWindow` |
| `follow_read_aloud_position` | method | 819–848 | 30 | — | `impl WorkspaceWindow` |
| `impl WorkspaceWindow` | impl | 8–2753 | 2746 | — | — |
| `jump_to_current_read_aloud_chunk` | method | 423–433 | 11 | — | `impl WorkspaceWindow` |
| `keep_read_aloud_plan_after_document_change` | method | 1396–1413 | 18 | — | `impl WorkspaceWindow` |
| `minimize_read_aloud_panel` | method | 415–421 | 7 | — | `impl WorkspaceWindow` |
| `move_read_aloud` | method | 1282–1321 | 40 | pub(super) | `impl WorkspaceWindow` |
| `on_read_aloud_next` | method | 1438–1445 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_read_aloud_next_paragraph` | method | 1456–1463 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_read_aloud_previous` | method | 1429–1436 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_read_aloud_previous_paragraph` | method | 1447–1454 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_stop_read_aloud` | method | 1465–1472 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_toggle_read_aloud` | method | 1420–1427 | 8 | pub(super) | `impl WorkspaceWindow` |
| `on_toggle_read_aloud_follow` | method | 1474–1481 | 8 | pub(super) | `impl WorkspaceWindow` |
| `open_read_aloud_panel` | method | 391–396 | 6 | — | `impl WorkspaceWindow` |
| `open_read_aloud_settings` | method | 435–440 | 6 | — | `impl WorkspaceWindow` |
| `pause_read_aloud_clock` | method | 307–315 | 9 | pub(super) | `impl WorkspaceWindow` |
| `plugin_tts_backend` | method | 9–30 | 22 | — | `impl WorkspaceWindow` |
| `prefetch_read_aloud_following` | method | 894–918 | 25 | pub(super) | `impl WorkspaceWindow` |
| `queue_read_aloud_window` | method | 880–892 | 13 | — | `impl WorkspaceWindow` |
| `rail_read_aloud_button` | method | 1483–1500 | 18 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_backend_from_settings` | method | 32–45 | 14 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_buffer_debug_line` | method | 493–561 | 69 | — | `impl WorkspaceWindow` |
| `read_aloud_buffer_state_color` | method | 563–572 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_elapsed_in_chunk` | method | 286–298 | 13 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_highlights` | method | 1370–1394 | 25 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_is_audible` | method | 785–798 | 14 | — | `impl WorkspaceWindow` |
| `read_aloud_recording_debug_line` | method | 615–665 | 51 | — | `impl WorkspaceWindow` |
| `read_aloud_render_count` | method | 1134–1137 | 4 | — | `impl WorkspaceWindow` |
| `read_aloud_render_queue_lines` | method | 1139–1168 | 30 | — | `impl WorkspaceWindow` |
| `read_aloud_running_anchor` | method | 300–305 | 6 | — | `impl WorkspaceWindow` |
| `read_aloud_segment_state_color` | method | 574–583 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_session_active` | method | 800–817 | 18 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_status_label` | method | 474–491 | 18 | — | `impl WorkspaceWindow` |
| `read_aloud_targets_active_document` | method | 767–783 | 17 | pub(super) | `impl WorkspaceWindow` |
| `read_aloud_timeline_bucket_color` | method | 585–613 | 29 | — | `impl WorkspaceWindow` |
| `refresh_read_aloud_after_document_change` | method | 1332–1368 | 37 | — | `impl WorkspaceWindow` |
| `render_read_aloud_document_change_prompt` | method | 2596–2688 | 93 | pub(super) | `impl WorkspaceWindow` |
| `render_read_aloud_launch_panel` | method | 1853–2494 | 642 | pub(super) | `impl WorkspaceWindow` |
| `render_read_aloud_sidebar` | method | 1502–1851 | 350 | pub(super) | `impl WorkspaceWindow` |
| `render_tts_consent_overlay` | method | 2496–2594 | 99 | pub(super) | `impl WorkspaceWindow` |
| `reset_read_aloud_clock` | method | 317–328 | 12 | — | `impl WorkspaceWindow` |
| `reveal_read_aloud_file` | method | 850–878 | 29 | pub(super) | `impl WorkspaceWindow` |
| `seek_read_aloud_to` | method | 1260–1280 | 21 | — | `impl WorkspaceWindow` |
| `select_read_aloud_provider` | method | 47–71 | 25 | pub(super) | `impl WorkspaceWindow` |
| `set_read_aloud_follow` | method | 196–219 | 24 | — | `impl WorkspaceWindow` |
| `start_next_read_aloud_render` | method | 1109–1118 | 10 | pub(super) | `impl WorkspaceWindow` |
| `start_read_aloud_from_ui` | method | 184–194 | 11 | — | `impl WorkspaceWindow` |
| `start_read_aloud_plan` | method | 667–684 | 18 | — | `impl WorkspaceWindow` |
| `start_read_aloud_render_job` | method | 1102–1107 | 6 | — | `impl WorkspaceWindow` |
| `status_read_aloud_button` | method | 2690–2752 | 63 | pub(super) | `impl WorkspaceWindow` |
| `stop_read_aloud` | method | 1323–1330 | 8 | pub(super) | `impl WorkspaceWindow` |
| `stop_read_aloud_after_document_change` | method | 1415–1418 | 4 | — | `impl WorkspaceWindow` |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `toggle_read_aloud` | method | 977–1054 | 78 | pub(super) | `impl WorkspaceWindow` |
| `toggle_read_aloud_panel` | method | 398–402 | 5 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud_recording` | method | 1170–1227 | 58 | — | `impl WorkspaceWindow` |
| `update_read_aloud_offset` | method | 377–389 | 13 | pub(super) | `impl WorkspaceWindow` |

</details>

<a id="f17-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/read_aloud.rs` -o `crates/app/src/ui/window/read_aloud.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f18"></a>

## File 19 — `crates/app/src/ui/window/read_aloud_helpers.rs`

<a id="f18-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 59 |
| Bytes | 3011 (2.9 KiB) |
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
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `read_aloud_highlight_for_revision` — 21 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f18-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 3 | 50 | 84.7% |
| use | 1 | 1 | 1.7% |
| module attr | 4 | 4 | 6.8% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 3 — `&self` 0, `&mut self` 0, `self` 0, no receiver 3, `async` 0
- **Visibility**: 0 `pub`, 3 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 3 / 3 (100.0%) of documentable items

<a id="f18-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use read_aloud_helper… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–28          21  fn            pub(super)   read_aloud_highlight_for_revision                                
    30–49          20  fn            pub(super)   read_aloud_offset_in_chunk                                       
    51–59           9  fn            pub(super)   read_aloud_position                                              
```

<a id="f18-impls"></a>

### Impls

_No impl blocks._

<a id="f18-traits"></a>

### Traits

_No trait definitions._

<a id="f18-fns"></a>

### Free functions

3 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–28 | 21 | pub(super) | 0 | 1 | `read_aloud_highlight_for_revision` | Whether the Read Aloud highlight belongs to the document revision currently on screen. |
| 30–49 | 20 | pub(super) | 0 | 0 | `read_aloud_offset_in_chunk` | The source byte a spoken fraction of the chunk names. |
| 51–59 | 9 | pub(super) | 0 | 0 | `read_aloud_position` | The position inside the chunk being spoken, from the frozen part and the still-running part. |

<a id="f18-types"></a>

### Types

_No type definitions._

<a id="f18-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f18-mods"></a>

### Modules

_No modules._

<a id="f18-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f18-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f18-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 8–28 | 21 | pub(super) | — | 0 | 1 | `read_aloud_highlight_for_revision` | — |
| 30–49 | 20 | pub(super) | — | 0 | 0 | `read_aloud_offset_in_chunk` | — |
| 51–59 | 9 | pub(super) | — | 0 | 0 | `read_aloud_position` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 8–28 | 21 | 1 | 0 | `read_aloud_highlight_for_revision` | — |
| 30–49 | 20 | 0 | 0 | `read_aloud_offset_in_chunk` | — |
| 51–59 | 9 | 0 | 0 | `read_aloud_position` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 8–28 | 21 | 0 | 1 | 1 | `read_aloud_highlight_for_revision` | — |
| 30–49 | 20 | 0 | 1 | 0 | `read_aloud_offset_in_chunk` | — |
| 51–59 | 9 | 0 | 1 | 0 | `read_aloud_position` | — |

<a id="f18-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

3 node(s), 0 resolved edge(s). 6 distinct call(s) on a receiver other than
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
| `read_aloud_highlight_for_revision` | fn | 8–28 | pub(super) | — |
| `read_aloud_offset_in_chunk` | fn | 30–49 | pub(super) | — |
| `read_aloud_position` | fn | 51–59 | pub(super) | — |

</details>

<a id="f18-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f18-docs"></a>

### Documentation coverage

3 / 3 (100.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 3 | 3 | 100.0% | 25 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f18-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–28 | pub(super) | fn | `read_aloud_highlight_for_revision` | `pub(super) fn read_aloud_highlight_for_revision(plan: Option<(DocumentId, Revision)>, accepted_stale: Option<(DocumentI…` |
| 30–49 | pub(super) | fn | `read_aloud_offset_in_chunk` | `pub(super) fn read_aloud_offset_in_chunk(spoken_source: &[SourceOffset], fraction: f64) -> Option<usize>` |
| 51–59 | pub(super) | fn | `read_aloud_position` | `pub(super) fn read_aloud_position(accumulated: Duration, running: Option<Duration>) -> Duration` |

<a id="f18-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f18-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f18-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 4 | 6.8% |
| Comment | 29 | 49.2% |
| Code | 26 | 44.1% |
| Total | 59 | 100% |

- Inside a top-level item (attributes and doc comments included): **55** (93.2%)
- Outside every top-level item: **4** — 4 blank, 0 comment, 0 code

<a id="f18-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f18-index"></a>

### Index A–Z

Every item, alphabetically. 8 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use read_aloud_he…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use read_aloud_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `read_aloud_highlight_for_revision` | fn | 8–28 | 21 | pub(super) | — |
| `read_aloud_offset_in_chunk` | fn | 30–49 | 20 | pub(super) | — |
| `read_aloud_position` | fn | 51–59 | 9 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f18-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/read_aloud_helpers.rs` -o `crates/app/src/ui/window/read_aloud_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f19"></a>

## File 20 — `crates/app/src/ui/window/rename_helpers.rs`

<a id="f19-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 149 |
| Bytes | 5223 (5.1 KiB) |
| Top-level items | 17 |
| Items (nested included) | 17 |
| Functions & methods | 12 |
| Free functions | 12 — 12 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 1 / 12 (8.3%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `apply_rename_pointer_press` — 23 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f19-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 12 | 131 | 87.9% |
| use | 1 | 1 | 0.7% |
| module attr | 4 | 4 | 2.7% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 12 — `&self` 0, `&mut self` 0, `self` 0, no receiver 12, `async` 0
- **Visibility**: 0 `pub`, 12 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 1 / 12 (8.3%) of documentable items

<a id="f19-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use rename_helpers::*… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–21          14  fn            pub(super)   rename_cursor_for_position                                       
    23–45          23  fn            pub(super)   apply_rename_pointer_press                                       
    47–51           5  fn            pub(super)   rename_selection_range                                           
    53–59           7  fn            pub(super)   rename_prepare_selection                                         
    61–69           9  fn            pub(super)   rename_finish_selection                                          
    71–77           7  fn            pub(super)   rename_finish_pointer_selection                                  
    79–87           9  fn            pub(super)   delete_rename_selection                                          
    89–99          11  fn            pub(super)   replace_rename_selection                                         
   101–120         20  fn            pub(super)   sanitize_save_suggestion                                         
   122–124          3  fn            pub(super)   normalize_rename_stem                                            
   126–133          8  fn            pub(super)   rename_scroll_offset                                             
   135–149         15  fn            pub(super)   rename_lane_width                                                
```

<a id="f19-impls"></a>

### Impls

_No impl blocks._

<a id="f19-traits"></a>

### Traits

_No trait definitions._

<a id="f19-fns"></a>

### Free functions

12 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–21 | 14 | pub(super) | 2 | 1 | `rename_cursor_for_position` | — |
| 23–45 | 23 | pub(super) | 4 | 4 | `apply_rename_pointer_press` | — |
| 47–51 | 5 | pub(super) | 0 | 1 | `rename_selection_range` | — |
| 53–59 | 7 | pub(super) | 2 | 2 | `rename_prepare_selection` | — |
| 61–69 | 9 | pub(super) | 1 | 2 | `rename_finish_selection` | — |
| 71–77 | 7 | pub(super) | 1 | 3 | `rename_finish_pointer_selection` | — |
| 79–87 | 9 | pub(super) | 0 | 1 | `delete_rename_selection` | — |
| 89–99 | 11 | pub(super) | 1 | 2 | `replace_rename_selection` | — |
| 101–120 | 20 | pub(super) | 3 | 5 | `sanitize_save_suggestion` | — |
| 122–124 | 3 | pub(super) | 0 | 0 | `normalize_rename_stem` | — |
| 126–133 | 8 | pub(super) | 0 | 0 | `rename_scroll_offset` | — |
| 135–149 | 15 | pub(super) | 0 | 1 | `rename_lane_width` | The width a rename lane actually painted, or `estimate` while no frame has measured it yet. |

<a id="f19-types"></a>

### Types

_No type definitions._

<a id="f19-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f19-mods"></a>

### Modules

_No modules._

<a id="f19-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f19-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f19-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 23–45 | 23 | pub(super) | — | 4 | 4 | `apply_rename_pointer_press` | — |
| 101–120 | 20 | pub(super) | — | 3 | 5 | `sanitize_save_suggestion` | — |
| 135–149 | 15 | pub(super) | — | 0 | 1 | `rename_lane_width` | — |
| 8–21 | 14 | pub(super) | — | 2 | 1 | `rename_cursor_for_position` | — |
| 89–99 | 11 | pub(super) | — | 1 | 2 | `replace_rename_selection` | — |
| 61–69 | 9 | pub(super) | — | 1 | 2 | `rename_finish_selection` | — |
| 79–87 | 9 | pub(super) | — | 0 | 1 | `delete_rename_selection` | — |
| 126–133 | 8 | pub(super) | — | 0 | 0 | `rename_scroll_offset` | — |
| 53–59 | 7 | pub(super) | — | 2 | 2 | `rename_prepare_selection` | — |
| 71–77 | 7 | pub(super) | — | 1 | 3 | `rename_finish_pointer_selection` | — |
| 47–51 | 5 | pub(super) | — | 0 | 1 | `rename_selection_range` | — |
| 122–124 | 3 | pub(super) | — | 0 | 0 | `normalize_rename_stem` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 101–120 | 20 | 5 | 3 | `sanitize_save_suggestion` | — |
| 23–45 | 23 | 4 | 4 | `apply_rename_pointer_press` | — |
| 71–77 | 7 | 3 | 1 | `rename_finish_pointer_selection` | — |
| 89–99 | 11 | 2 | 1 | `replace_rename_selection` | — |
| 61–69 | 9 | 2 | 1 | `rename_finish_selection` | — |
| 53–59 | 7 | 2 | 2 | `rename_prepare_selection` | — |
| 135–149 | 15 | 1 | 0 | `rename_lane_width` | — |
| 8–21 | 14 | 1 | 2 | `rename_cursor_for_position` | — |
| 79–87 | 9 | 1 | 0 | `delete_rename_selection` | — |
| 47–51 | 5 | 1 | 0 | `rename_selection_range` | — |
| 126–133 | 8 | 0 | 0 | `rename_scroll_offset` | — |
| 122–124 | 3 | 0 | 0 | `normalize_rename_stem` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 23–45 | 23 | 4 | 5 | 4 | `apply_rename_pointer_press` | — |
| 101–120 | 20 | 3 | 4 | 5 | `sanitize_save_suggestion` | — |
| 8–21 | 14 | 2 | 3 | 1 | `rename_cursor_for_position` | — |
| 53–59 | 7 | 2 | 3 | 2 | `rename_prepare_selection` | — |
| 89–99 | 11 | 1 | 2 | 2 | `replace_rename_selection` | — |
| 61–69 | 9 | 1 | 2 | 2 | `rename_finish_selection` | — |
| 71–77 | 7 | 1 | 2 | 3 | `rename_finish_pointer_selection` | — |
| 135–149 | 15 | 0 | 1 | 1 | `rename_lane_width` | — |
| 79–87 | 9 | 0 | 1 | 1 | `delete_rename_selection` | — |
| 126–133 | 8 | 0 | 1 | 0 | `rename_scroll_offset` | — |
| 47–51 | 5 | 0 | 1 | 1 | `rename_selection_range` | — |
| 122–124 | 3 | 0 | 1 | 0 | `normalize_rename_stem` | — |

<a id="f19-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

12 node(s), 2 resolved edge(s). 38 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 9 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `rename_cursor_for_position` | fn | 8–21 | pub(super) | — |
| `apply_rename_pointer_press` | fn | 23–45 | pub(super) | — |
| `rename_prepare_selection` | fn | 53–59 | pub(super) | — |
| `rename_finish_selection` | fn | 61–69 | pub(super) | — |
| `rename_finish_pointer_selection` | fn | 71–77 | pub(super) | — |
| `sanitize_save_suggestion` | fn | 101–120 | pub(super) | — |
| `normalize_rename_stem` | fn | 122–124 | pub(super) | — |
| `rename_scroll_offset` | fn | 126–133 | pub(super) | — |
| `rename_lane_width` | fn | 135–149 | pub(super) | — |

</details>

<a id="f19-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f19-docs"></a>

### Documentation coverage

1 / 12 (8.3%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 12 | 1 | 8.3% | 8 |

**Non-private items with no doc comment** — 11 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–21 | pub(super) | fn | `rename_cursor_for_position` | — |
| 23–45 | pub(super) | fn | `apply_rename_pointer_press` | — |
| 47–51 | pub(super) | fn | `rename_selection_range` | — |
| 53–59 | pub(super) | fn | `rename_prepare_selection` | — |
| 61–69 | pub(super) | fn | `rename_finish_selection` | — |
| 71–77 | pub(super) | fn | `rename_finish_pointer_selection` | — |
| 79–87 | pub(super) | fn | `delete_rename_selection` | — |
| 89–99 | pub(super) | fn | `replace_rename_selection` | — |
| 101–120 | pub(super) | fn | `sanitize_save_suggestion` | — |
| 122–124 | pub(super) | fn | `normalize_rename_stem` | — |
| 126–133 | pub(super) | fn | `rename_scroll_offset` | — |

<a id="f19-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–21 | pub(super) | fn | `rename_cursor_for_position` | `pub(super) fn rename_cursor_for_position(layout: &TextLayout, position: Point<Pixels>) -> usize` |
| 23–45 | pub(super) | fn | `apply_rename_pointer_press` | `pub(super) fn apply_rename_pointer_press(edit: &mut RenameEdit, cursor: usize, event: &MouseDownEvent)` |
| 47–51 | pub(super) | fn | `rename_selection_range` | `pub(super) fn rename_selection_range(edit: &RenameEdit) -> Option<Range<usize>>` |
| 53–59 | pub(super) | fn | `rename_prepare_selection` | `pub(super) fn rename_prepare_selection(edit: &mut RenameEdit, extend: bool)` |
| 61–69 | pub(super) | fn | `rename_finish_selection` | `pub(super) fn rename_finish_selection(edit: &mut RenameEdit, extend: bool)` |
| 71–77 | pub(super) | fn | `rename_finish_pointer_selection` | `pub(super) fn rename_finish_pointer_selection(edit: &mut RenameEdit)` |
| 79–87 | pub(super) | fn | `delete_rename_selection` | `pub(super) fn delete_rename_selection(edit: &mut RenameEdit) -> bool` |
| 89–99 | pub(super) | fn | `replace_rename_selection` | `pub(super) fn replace_rename_selection(edit: &mut RenameEdit, text: &str)` |
| 101–120 | pub(super) | fn | `sanitize_save_suggestion` | `pub(super) fn sanitize_save_suggestion(value: &str) -> String` |
| 122–124 | pub(super) | fn | `normalize_rename_stem` | `pub(super) fn normalize_rename_stem(value: &str) -> String` |
| 126–133 | pub(super) | fn | `rename_scroll_offset` | `pub(super) fn rename_scroll_offset(caret_x: f32, text_width: f32, viewport_width: f32) -> f32` |
| 135–149 | pub(super) | fn | `rename_lane_width` | `pub(super) fn rename_lane_width(captured: Option<Bounds<Pixels>>, estimate: f32) -> f32` |

<a id="f19-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f19-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f19-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 13 | 8.7% |
| Comment | 12 | 8.1% |
| Code | 124 | 83.2% |
| Total | 149 | 100% |

- Inside a top-level item (attributes and doc comments included): **136** (91.3%)
- Outside every top-level item: **13** — 13 blank, 0 comment, 0 code

<a id="f19-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **11 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f19-docs)

<a id="f19-index"></a>

### Index A–Z

Every item, alphabetically. 17 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use rename_helper…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use rename_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `apply_rename_pointer_press` | fn | 23–45 | 23 | pub(super) | — |
| `delete_rename_selection` | fn | 79–87 | 9 | pub(super) | — |
| `normalize_rename_stem` | fn | 122–124 | 3 | pub(super) | — |
| `rename_cursor_for_position` | fn | 8–21 | 14 | pub(super) | — |
| `rename_finish_pointer_selection` | fn | 71–77 | 7 | pub(super) | — |
| `rename_finish_selection` | fn | 61–69 | 9 | pub(super) | — |
| `rename_lane_width` | fn | 135–149 | 15 | pub(super) | — |
| `rename_prepare_selection` | fn | 53–59 | 7 | pub(super) | — |
| `rename_scroll_offset` | fn | 126–133 | 8 | pub(super) | — |
| `rename_selection_range` | fn | 47–51 | 5 | pub(super) | — |
| `replace_rename_selection` | fn | 89–99 | 11 | pub(super) | — |
| `sanitize_save_suggestion` | fn | 101–120 | 20 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f19-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/rename_helpers.rs` -o `crates/app/src/ui/window/rename_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f20"></a>

## File 21 — `crates/app/src/ui/window/search_helpers.rs`

<a id="f20-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 209 |
| Bytes | 7948 (7.8 KiB) |
| Top-level items | 16 |
| Items (nested included) | 16 |
| Functions & methods | 11 |
| Free functions | 11 — 11 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 6 / 11 (54.5%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `rebase_source_ranges_after_edit` — 41 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f20-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 11 | 185 | 88.5% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 1.9% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 11 — `&self` 0, `&mut self` 0, `self` 0, no receiver 11, `async` 0
- **Visibility**: 0 `pub`, 11 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 6 / 11 (54.5%) of documentable items

<a id="f20-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use search_helpers::*… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–14           7  fn            pub(super)   find_field_slot                                                  
    16–22           7  fn            pub(super)   search_result_tooltip_key                                        
    24–44          21  fn            pub(super)   spotlight_title_text                                             
    46–57          12  fn            pub(super)   spotlight_highlight_terms                                        
    59–99          41  fn            pub(super)   rebase_source_ranges_after_edit                                  
   108–113          6  fn            pub(super)   normalize_editor_paste_text                                      
   115–147         33  fn            pub(super)   filter_match_highlights                                          
   149–160         12  fn            pub(super)   compact_single_line_preview                                      
   162–185         24  fn            pub(super)   replacement_summary                                              
   187–194          8  fn            pub(super)   character_count                                                  
   196–209         14  fn            pub(super)   selected_character_count                                         
```

<a id="f20-impls"></a>

### Impls

_No impl blocks._

<a id="f20-traits"></a>

### Traits

_No trait definitions._

<a id="f20-fns"></a>

### Free functions

11 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–14 | 7 | pub(super) | 2 | 1 | `find_field_slot` | Which slot of `find_input_bounds` a find field's hit-test bounds live in. |
| 16–22 | 7 | pub(super) | 0 | 0 | `search_result_tooltip_key` | The tooltip key for the search result at `index`. |
| 24–44 | 21 | pub(super) | 0 | 2 | `spotlight_title_text` | A palette row's title with the query's own terms picked out. |
| 46–57 | 12 | pub(super) | 0 | 0 | `spotlight_highlight_terms` | The terms a palette row should be highlighted against. |
| 59–99 | 41 | pub(super) | 6 | 4 | `rebase_source_ranges_after_edit` | — |
| 108–113 | 6 | pub(super) | 1 | 1 | `normalize_editor_paste_text` | — |
| 115–147 | 33 | pub(super) | 0 | 2 | `filter_match_highlights` | The match highlight for a filtered row's label. |
| 149–160 | 12 | pub(super) | 1 | 1 | `compact_single_line_preview` | — |
| 162–185 | 24 | pub(super) | 1 | 3 | `replacement_summary` | — |
| 187–194 | 8 | pub(super) | 1 | 2 | `character_count` | `1 character` / `3 characters` -- a count a person would read out loud. |
| 196–209 | 14 | pub(super) | 1 | 1 | `selected_character_count` | — |

<a id="f20-types"></a>

### Types

_No type definitions._

<a id="f20-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f20-mods"></a>

### Modules

_No modules._

<a id="f20-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f20-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f20-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 59–99 | 41 | pub(super) | — | 6 | 4 | `rebase_source_ranges_after_edit` | — |
| 115–147 | 33 | pub(super) | — | 0 | 2 | `filter_match_highlights` | — |
| 162–185 | 24 | pub(super) | — | 1 | 3 | `replacement_summary` | — |
| 24–44 | 21 | pub(super) | — | 0 | 2 | `spotlight_title_text` | — |
| 196–209 | 14 | pub(super) | — | 1 | 1 | `selected_character_count` | — |
| 46–57 | 12 | pub(super) | — | 0 | 0 | `spotlight_highlight_terms` | — |
| 149–160 | 12 | pub(super) | — | 1 | 1 | `compact_single_line_preview` | — |
| 187–194 | 8 | pub(super) | — | 1 | 2 | `character_count` | — |
| 8–14 | 7 | pub(super) | — | 2 | 1 | `find_field_slot` | — |
| 16–22 | 7 | pub(super) | — | 0 | 0 | `search_result_tooltip_key` | — |
| 108–113 | 6 | pub(super) | — | 1 | 1 | `normalize_editor_paste_text` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 59–99 | 41 | 4 | 6 | `rebase_source_ranges_after_edit` | — |
| 162–185 | 24 | 3 | 1 | `replacement_summary` | — |
| 115–147 | 33 | 2 | 0 | `filter_match_highlights` | — |
| 24–44 | 21 | 2 | 0 | `spotlight_title_text` | — |
| 187–194 | 8 | 2 | 1 | `character_count` | — |
| 196–209 | 14 | 1 | 1 | `selected_character_count` | — |
| 149–160 | 12 | 1 | 1 | `compact_single_line_preview` | — |
| 8–14 | 7 | 1 | 2 | `find_field_slot` | — |
| 108–113 | 6 | 1 | 1 | `normalize_editor_paste_text` | — |
| 46–57 | 12 | 0 | 0 | `spotlight_highlight_terms` | — |
| 16–22 | 7 | 0 | 0 | `search_result_tooltip_key` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 59–99 | 41 | 6 | 7 | 4 | `rebase_source_ranges_after_edit` | — |
| 8–14 | 7 | 2 | 3 | 1 | `find_field_slot` | — |
| 162–185 | 24 | 1 | 2 | 3 | `replacement_summary` | — |
| 196–209 | 14 | 1 | 2 | 1 | `selected_character_count` | — |
| 149–160 | 12 | 1 | 2 | 1 | `compact_single_line_preview` | — |
| 187–194 | 8 | 1 | 2 | 2 | `character_count` | — |
| 108–113 | 6 | 1 | 2 | 1 | `normalize_editor_paste_text` | — |
| 115–147 | 33 | 0 | 1 | 2 | `filter_match_highlights` | — |
| 24–44 | 21 | 0 | 1 | 2 | `spotlight_title_text` | — |
| 46–57 | 12 | 0 | 1 | 0 | `spotlight_highlight_terms` | — |
| 16–22 | 7 | 0 | 1 | 0 | `search_result_tooltip_key` | — |

<a id="f20-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

11 node(s), 0 resolved edge(s). 38 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 11 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `find_field_slot` | fn | 8–14 | pub(super) | — |
| `search_result_tooltip_key` | fn | 16–22 | pub(super) | — |
| `spotlight_title_text` | fn | 24–44 | pub(super) | — |
| `spotlight_highlight_terms` | fn | 46–57 | pub(super) | — |
| `rebase_source_ranges_after_edit` | fn | 59–99 | pub(super) | — |
| `normalize_editor_paste_text` | fn | 108–113 | pub(super) | — |
| `filter_match_highlights` | fn | 115–147 | pub(super) | — |
| `compact_single_line_preview` | fn | 149–160 | pub(super) | — |
| `replacement_summary` | fn | 162–185 | pub(super) | — |
| `character_count` | fn | 187–194 | pub(super) | — |
| `selected_character_count` | fn | 196–209 | pub(super) | — |

</details>

<a id="f20-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f20-docs"></a>

### Documentation coverage

6 / 11 (54.5%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 11 | 6 | 54.5% | 30 |

**Non-private items with no doc comment** — 5 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 59–99 | pub(super) | fn | `rebase_source_ranges_after_edit` | — |
| 108–113 | pub(super) | fn | `normalize_editor_paste_text` | — |
| 149–160 | pub(super) | fn | `compact_single_line_preview` | — |
| 162–185 | pub(super) | fn | `replacement_summary` | — |
| 196–209 | pub(super) | fn | `selected_character_count` | — |

<a id="f20-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–14 | pub(super) | fn | `find_field_slot` | `pub(super) fn find_field_slot(field: FindField) -> usize` |
| 16–22 | pub(super) | fn | `search_result_tooltip_key` | `pub(super) fn search_result_tooltip_key(index: usize) -> String` |
| 24–44 | pub(super) | fn | `spotlight_title_text` | `pub(super) fn spotlight_title_text(title: &str, terms: &[String]) -> StyledText` |
| 46–57 | pub(super) | fn | `spotlight_highlight_terms` | `pub(super) fn spotlight_highlight_terms(query: &str, navigation_layout: Option<&str>) -> Vec<String>` |
| 59–99 | pub(super) | fn | `rebase_source_ranges_after_edit` | `pub(super) fn rebase_source_ranges_after_edit(ranges: &[Range<SourceOffset>], outcome: &EditOutcome) -> Arc<[Range<Sour…` |
| 108–113 | pub(super) | fn | `normalize_editor_paste_text` | `pub(super) fn normalize_editor_paste_text(text: &str) -> String` |
| 115–147 | pub(super) | fn | `filter_match_highlights` | `pub(super) fn filter_match_highlights(filter: &FilterField, text: &str) -> Vec<(std::ops::Range<usize>, HighlightStyle)>` |
| 149–160 | pub(super) | fn | `compact_single_line_preview` | `pub(super) fn compact_single_line_preview(value: &str, max_chars: usize) -> String` |
| 162–185 | pub(super) | fn | `replacement_summary` | `pub(super) fn replacement_summary(source: &str, edits: &[SourceTextEdit]) -> String` |
| 187–194 | pub(super) | fn | `character_count` | `pub(super) fn character_count(count: usize) -> String` |
| 196–209 | pub(super) | fn | `selected_character_count` | `pub(super) fn selected_character_count(source: &str, selection: Option<(SourceOffset, SourceOffset)>) -> Option<usize>` |

<a id="f20-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f20-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f20-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 14 | 6.7% |
| Comment | 44 | 21.1% |
| Code | 151 | 72.2% |
| Total | 209 | 100% |

- Inside a top-level item (attributes and doc comments included): **190** (90.9%)
- Outside every top-level item: **19** — 13 blank, 6 comment, 0 code

**`//` comments that belong to no item** — 1 block(s), the file's own section dividers
and free-floating notes. They are the author's map; comparing them with the one above is
often the fastest way to find a section that has outgrown its comment.

| Lines | Comment |
|---|---|
| 101–106 | // GPUI 0.2.2 maps `text_ellipsis()` to its truncating text-overflow path. On macOS |

<a id="f20-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **5 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f20-docs)

<a id="f20-index"></a>

### Index A–Z

Every item, alphabetically. 16 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use search_helper…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use search_helpers`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `character_count` | fn | 187–194 | 8 | pub(super) | — |
| `compact_single_line_preview` | fn | 149–160 | 12 | pub(super) | — |
| `filter_match_highlights` | fn | 115–147 | 33 | pub(super) | — |
| `find_field_slot` | fn | 8–14 | 7 | pub(super) | — |
| `normalize_editor_paste_text` | fn | 108–113 | 6 | pub(super) | — |
| `rebase_source_ranges_after_edit` | fn | 59–99 | 41 | pub(super) | — |
| `replacement_summary` | fn | 162–185 | 24 | pub(super) | — |
| `search_result_tooltip_key` | fn | 16–22 | 7 | pub(super) | — |
| `selected_character_count` | fn | 196–209 | 14 | pub(super) | — |
| `spotlight_highlight_terms` | fn | 46–57 | 12 | pub(super) | — |
| `spotlight_title_text` | fn | 24–44 | 21 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |

</details>

<a id="f20-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/search_helpers.rs` -o `crates/app/src/ui/window/search_helpers.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f21"></a>

## File 22 — `crates/app/src/ui/window/settings.rs`

<a id="f21-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `impl SettingsWindow` — 2227 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl SettingsWindow` | impl | 87–2313 | 2227 | 92.6% | 38 items |
| `impl Render for SettingsWindow` | trait impl | 2315–2404 | 90 | 3.7% | 1 items |
| `SettingsWindow` | struct | 10–30 | 21 | 0.9% | 16 members |

<a id="f21-summary"></a>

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

<a id="f21-lines"></a>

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
    87–2313      2227  impl          —            impl SettingsWindow                                              → [impl](#f21-at-87)
  2315–2404        90  trait impl    —            impl Render for SettingsWindow                                   → [impl](#f21-at-2315)
```

<a id="f21-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsWindow`](#f21-at-87) | impl | 87–2313 | 2227 | 92.6% | 38 | 38 |
| [`impl Render for SettingsWindow`](#f21-at-2315) | trait impl | 2315–2404 | 90 | 3.7% | 1 | 1 |

<a id="f21-at-87"></a>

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

<a id="f21-at-2315"></a>

#### `impl Render for SettingsWindow` — lines 2315–2404 · 90 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2316–2403 | 88 | — | &mut self | 0 | 2 | `render` | — |

<a id="f21-traits"></a>

### Traits

_No trait definitions._

<a id="f21-fns"></a>

### Free functions

1 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 32–85 | 54 | — | 3 | 2 | `validate_tts_manifest_exports` | — |

<a id="f21-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 10–30 | 21 | pub | struct | `SettingsWindow` | 16 | — | Standalone settings root. Settings keep their own presentation state, while every mutatio… |

<a id="f21-members"></a>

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

<a id="f21-mods"></a>

### Modules

_No modules._

<a id="f21-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f21-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f21-metrics"></a>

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

<a id="f21-graph"></a>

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

<a id="f21-clusters"></a>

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

<a id="f21-docs"></a>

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

<a id="f21-pub"></a>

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

<a id="f21-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 8–8 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L8 — `super::*`

</details>

<a id="f21-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f21-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 47 | 2.0% |
| Comment | 19 | 0.8% |
| Code | 2338 | 97.3% |
| Total | 2404 | 100% |

- Inside a top-level item (attributes and doc comments included): **2399** (99.8%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f21-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl SettingsWindow`.** 38 methods over 2227 lines (92.6% of the file) at 87–2313. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 2404 lines, 11 top-level items, 50 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl SettingsWindow::section_content` is 878 lines** (1435–2312) with 37 branches. Long and branchy: the body is doing several jobs at once.

4. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

5. **2 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f21-docs)

6. **`apply_to_workspace` is called from 5 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

7. **`impl SettingsWindow::section_content` nests 10 deep** (1435–2312). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

8. **`impl SettingsWindow::set_plugin_enabled` nests 10 deep** (596–666). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

9. **`impl SettingsWindow::install_local_theme` nests 8 deep** (317–368). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

10. **Fewer than half of the documentable items are documented** (1 / 43). In a file this size the doc comment is the only thing that survives a move.

11. **9 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

<a id="f21-index"></a>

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

<a id="f21-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f22"></a>

## File 23 — `crates/app/src/ui/window/table_layout.rs`

<a id="f22-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `table_column_metrics_px` — 59 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f22-summary"></a>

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

<a id="f22-lines"></a>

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

<a id="f22-impls"></a>

### Impls

_No impl blocks._

<a id="f22-traits"></a>

### Traits

_No trait definitions._

<a id="f22-fns"></a>

### Free functions

3 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–48 | 41 | pub(super) | 3 | 2 | `measure_table_text` | Shape `text` as a single unwrapped line and return its width in pixels. |
| 50–108 | 59 | pub(super) | 2 | 1 | `table_column_metrics_px` | Measure — or reuse — the min-content and max-content pixel width of every column of one table. |
| 110–142 | 33 | pub(super) | 1 | 4 | `table_cell_box_widths` | Split the width a table row has to fill into one border-box width per cell. |

<a id="f22-types"></a>

### Types

_No type definitions._

<a id="f22-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f22-mods"></a>

### Modules

_No modules._

<a id="f22-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f22-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f22-metrics"></a>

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

<a id="f22-graph"></a>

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

<a id="f22-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f22-docs"></a>

### Documentation coverage

3 / 3 (100.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 3 | 3 | 100.0% | 22 |

**Non-private items with no doc comment** — 0 of them

_None._

<a id="f22-pub"></a>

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

<a id="f22-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f22-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f22-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 4 | 2.8% |
| Comment | 31 | 21.8% |
| Code | 107 | 75.4% |
| Total | 142 | 100% |

- Inside a top-level item (attributes and doc comments included): **138** (97.2%)
- Outside every top-level item: **4** — 4 blank, 0 comment, 0 code

<a id="f22-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

<a id="f22-index"></a>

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

<a id="f22-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f23"></a>

## File 24 — `crates/app/src/ui/window/tests.rs`

<a id="f23-overview"></a>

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
| Parsed from commit | `a36b80c` |
| Working tree | clean |
| Largest item | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` — 65 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl PageSim` | impl | 58–116 | 59 | 3.4% | 5 items |
| `PageSim` | struct | 44–56 | 13 | 0.7% | 4 members |

<a id="f23-summary"></a>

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

<a id="f23-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  use           —            super::*                                                         
     3–16          14  fn            —            find_counter_reads_as_a_sentence_and_clamps_a_stale_index        
    18–42          25  fn            —            a_page_step_is_one_viewport_less_the_overlap                     
    44–56          13  struct        —            PageSim                                                          
    58–116         59  impl          —            impl PageSim                                                     → [impl](#f23-at-58)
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

<a id="f23-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl PageSim`](#f23-at-58) | impl | 58–116 | 59 | 3.4% | 5 | 5 |

<a id="f23-at-58"></a>

#### `impl PageSim` — lines 58–116 · 59 lines · 5 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 59–61 | 3 | — | &self | 0 | 0 | `top_of` | — |
| 63–67 | 5 | — | &self | 0 | 0 | `content` | The absolute content offset a `ListOffset` names — the only quantity that can be compared |
| 69–88 | 20 | — | &self | 2 | 2 | `offset_at` | The inverse of [`Self::content`]: the `ListOffset` that puts content offset `content` at |
| 90–101 | 12 | — | &self | 1 | 1 | `rows` | — |
| 103–115 | 13 | — | &self | 0 | 0 | `page_down` | One page down, through the real functions, with `snapshot` the frame they are given. |

<a id="f23-traits"></a>

### Traits

_No trait definitions._

<a id="f23-fns"></a>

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

<a id="f23-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 44–56 | 13 | — | struct | `PageSim` | 4 | — | A stand-in for the virtual list: fixed-height blocks, and the item boxes the list would p… |

<a id="f23-members"></a>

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

<a id="f23-mods"></a>

### Modules

_No modules._

<a id="f23-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 1183–1183 | — | const | `STABLE_STEP` | `const STABLE_STEP: f32` | — |
| 1184–1184 | — | const | `MEASURED_STEP` | `const MEASURED_STEP: f32` | — |

<a id="f23-tests"></a>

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

<a id="f23-metrics"></a>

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

<a id="f23-graph"></a>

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

<a id="f23-clusters"></a>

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

<a id="f23-docs"></a>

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

<a id="f23-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

_None._

<a id="f23-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 1–1 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L1 — `super::*`

</details>

<a id="f23-audit"></a>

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

<a id="f23-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 103 | 5.9% |
| Comment | 351 | 20.2% |
| Code | 1284 | 73.9% |
| Total | 1738 | 100% |

- Inside a top-level item (attributes and doc comments included): **1670** (96.1%)
- Outside every top-level item: **68** — 68 blank, 0 comment, 0 code

<a id="f23-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **`page_sim` is called from 6 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

2. **The tests are more than half the file** (1445 of 1738 lines, 57 test items). Move them to a sibling `tests` module file so the production code can be read on its own.

3. **Fewer than half of the documentable items are documented** (35 / 75). In a file this size the doc comment is the only thing that survives a move.

4. **46 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

5. **31 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

6. **237 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f23-index"></a>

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

<a id="f23-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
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

<a id="f24"></a>

## File 25 — `crates/app/src/ui/window/text_measure.rs`

<a id="f24-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 299 |
| Bytes | 11918 (11.6 KiB) |
| Top-level items | 11 |
| Items (nested included) | 12 |
| Functions & methods | 7 |
| Free functions | 7 — 6 top-level, 1 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 6 / 7 (85.7%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `excerpt_around_ranges_to_width` — 122 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f24-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 7 | 308 | 103.0% |
| use | 1 | 1 | 0.3% |
| module attr | 4 | 4 | 1.3% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 7 — `&self` 0, `&mut self` 0, `self` 0, no receiver 7, `async` 0
- **Visibility**: 0 `pub`, 6 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 6 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 6 / 7 (85.7%) of documentable items

<a id="f24-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use text_measure::*;`… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–31          24  fn            pub(super)   shaped_single_line_width                                         
    33–78          46  fn            pub(super)   trailing_ellipsis_to_width                                       
    80–201        122  fn            pub(super)   excerpt_around_ranges_to_width                                   
   203–240         38  fn            pub(super)   match_centred_char_window                                        
   242–252         11  fn            pub(super)   wrapped_row_index                                                
   254–299         46  fn            pub(super)   match_row_segments                                               
```

<a id="f24-impls"></a>

### Impls

_No impl blocks._

<a id="f24-traits"></a>

### Traits

_No trait definitions._

<a id="f24-fns"></a>

### Free functions

7 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–31 | 24 | pub(super) | 1 | 1 | `shaped_single_line_width` | — |
| 33–78 | 46 | pub(super) | 7 | 4 | `trailing_ellipsis_to_width` | UTF-8-safe trailing ellipsis for the GPUI 0.2.2 text-overflow workaround above. The caller |
| 80–201 | 122 | pub(super) | 5 | 3 | `excerpt_around_ranges_to_width` | A single-line excerpt of `value` that still contains `focus`, clipped to `max_width_px`. |
| 104–124 | 21 | — | 0 | 2 | `head_cut` | nested · Head-anchored cut with every range rebased onto the shorter text. |
| 203–240 | 38 | pub(super) | 3 | 2 | `match_centred_char_window` | Which char range of a value a match-centred excerpt should cover. |
| 242–252 | 11 | pub(super) | 0 | 1 | `wrapped_row_index` | The index of the **visual row** that `byte` starts, from the byte each wrap boundary opens. |
| 254–299 | 46 | pub(super) | 4 | 3 | `match_row_segments` | Split a byte range into one `(row, start, end)` triple per **visual row** it spans. |

<a id="f24-types"></a>

### Types

_No type definitions._

<a id="f24-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f24-mods"></a>

### Modules

_No modules._

<a id="f24-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f24-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f24-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 80–201 | 122 | pub(super) | — | 5 | 3 | `excerpt_around_ranges_to_width` | — |
| 33–78 | 46 | pub(super) | — | 7 | 4 | `trailing_ellipsis_to_width` | — |
| 254–299 | 46 | pub(super) | — | 4 | 3 | `match_row_segments` | — |
| 203–240 | 38 | pub(super) | — | 3 | 2 | `match_centred_char_window` | — |
| 8–31 | 24 | pub(super) | — | 1 | 1 | `shaped_single_line_width` | — |
| 104–124 | 21 | — | — | 0 | 2 | `head_cut` | `excerpt_around_ranges_to_width` |
| 242–252 | 11 | pub(super) | — | 0 | 1 | `wrapped_row_index` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 33–78 | 46 | 4 | 7 | `trailing_ellipsis_to_width` | — |
| 80–201 | 122 | 3 | 5 | `excerpt_around_ranges_to_width` | — |
| 254–299 | 46 | 3 | 4 | `match_row_segments` | — |
| 203–240 | 38 | 2 | 3 | `match_centred_char_window` | — |
| 104–124 | 21 | 2 | 0 | `head_cut` | `excerpt_around_ranges_to_width` |
| 8–31 | 24 | 1 | 1 | `shaped_single_line_width` | — |
| 242–252 | 11 | 1 | 0 | `wrapped_row_index` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 33–78 | 46 | 7 | 8 | 4 | `trailing_ellipsis_to_width` | — |
| 80–201 | 122 | 5 | 6 | 3 | `excerpt_around_ranges_to_width` | — |
| 254–299 | 46 | 4 | 5 | 3 | `match_row_segments` | — |
| 203–240 | 38 | 3 | 4 | 2 | `match_centred_char_window` | — |
| 8–31 | 24 | 1 | 2 | 1 | `shaped_single_line_width` | — |
| 104–124 | 21 | 0 | 1 | 2 | `head_cut` | `excerpt_around_ranges_to_width` |
| 242–252 | 11 | 0 | 1 | 1 | `wrapped_row_index` | — |

<a id="f24-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

7 node(s), 7 resolved edge(s). 58 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 0 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<a id="f24-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 5 | 8–240 | 251 | 83.9% | `shaped_single_line_width`, `trailing_ellipsis_to_width`, `excerpt_around_ranges_to_width`, `head_cut` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 5 items**

- `shaped_single_line_width` — 8–31
- `trailing_ellipsis_to_width` — 33–78
- `excerpt_around_ranges_to_width` — 80–201
- `head_cut` — 104–124
- `match_centred_char_window` — 203–240

</details>

<a id="f24-docs"></a>

### Documentation coverage

6 / 7 (85.7%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 7 | 6 | 85.7% | 52 |

**Non-private items with no doc comment** — 1 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–31 | pub(super) | fn | `shaped_single_line_width` | — |

<a id="f24-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–31 | pub(super) | fn | `shaped_single_line_width` | `pub(super) fn shaped_single_line_width(window: &mut Window, text: &str, font_family: &str, font_size_px: f32) -> f32` |
| 33–78 | pub(super) | fn | `trailing_ellipsis_to_width` | `pub(super) fn trailing_ellipsis_to_width(window: &mut Window, value: &str, max_width_px: f32, font_family: &str, font_s…` |
| 80–201 | pub(super) | fn | `excerpt_around_ranges_to_width` | `pub(super) fn excerpt_around_ranges_to_width(window: &mut Window, value: &str, focus: Range<usize>, ranges: &[Range<usi…` |
| 203–240 | pub(super) | fn | `match_centred_char_window` | `pub(super) fn match_centred_char_window(char_count: usize, focus_start_char: usize, focus_chars: usize, total_width_px:…` |
| 242–252 | pub(super) | fn | `wrapped_row_index` | `pub(super) fn wrapped_row_index(boundaries: impl Iterator<Item = usize>, byte: usize) -> usize` |
| 254–299 | pub(super) | fn | `match_row_segments` | `pub(super) fn match_row_segments(boundaries: &[usize], len: usize, range: Range<usize>) -> Vec<(usize, usize, usize)>` |

<a id="f24-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f24-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f24-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 9 | 3.0% |
| Comment | 62 | 20.7% |
| Code | 228 | 76.3% |
| Total | 299 | 100% |

- Inside a top-level item (attributes and doc comments included): **292** (97.7%)
- Outside every top-level item: **7** — 7 blank, 0 comment, 0 code

<a id="f24-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **1 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f24-docs)

<a id="f24-index"></a>

### Index A–Z

Every item, alphabetically. 12 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use text_measure:…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use text_measure`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `excerpt_around_ranges_to_width` | fn | 80–201 | 122 | pub(super) | — |
| `head_cut` | fn | 104–124 | 21 | — | `excerpt_around_ranges_to_width` |
| `match_centred_char_window` | fn | 203–240 | 38 | pub(super) | — |
| `match_row_segments` | fn | 254–299 | 46 | pub(super) | — |
| `shaped_single_line_width` | fn | 8–31 | 24 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `trailing_ellipsis_to_width` | fn | 33–78 | 46 | pub(super) | — |
| `wrapped_row_index` | fn | 242–252 | 11 | pub(super) | — |

</details>

<a id="f24-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/text_measure.rs` -o `crates/app/src/ui/window/text_measure.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f25"></a>

## File 26 — `crates/app/src/ui/window/text_utf16.rs`

<a id="f25-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 208 |
| Bytes | 7093 (6.9 KiB) |
| Top-level items | 18 |
| Items (nested included) | 18 |
| Functions & methods | 13 |
| Free functions | 13 — 13 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 2 / 13 (15.4%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `rename_word_range` — 39 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f25-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 13 | 189 | 90.9% |
| use | 1 | 1 | 0.5% |
| module attr | 4 | 4 | 1.9% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 13 — `&self` 0, `&mut self` 0, `self` 0, no receiver 13, `async` 0
- **Visibility**: 0 `pub`, 13 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 2 / 13 (15.4%) of documentable items

<a id="f25-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use text_utf16::*;` i… 
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–17          10  fn            pub(super)   clamp_char_boundary                                              
    19–27           9  fn            pub(super)   rename_word_class                                                
    29–67          39  fn            pub(super)   rename_word_range                                                
    69–83          15  fn            pub(crate)   word_range_utf16                                                 
    85–92           8  fn            pub(super)   previous_char_boundary                                           
    94–100          7  fn            pub(super)   next_char_boundary                                               
   102–123         22  fn            pub(super)   editor_platform_replacement_range                                
   125–132          8  fn            pub(super)   editor_selection_anchor_offset                                   
   134–143         10  fn            pub(super)   editor_current_selection_range                                   
   145–168         24  fn            pub(super)   editor_source_offset_from_utf16                                  
   170–177          8  fn            pub(super)   editor_source_range_from_utf16                                   
   179–187          9  fn            pub(super)   editor_utf16_range_from_source                                   
   189–208         20  fn            pub(crate)   utf8_offset_for_utf16_in_str                                     
```

<a id="f25-impls"></a>

### Impls

_No impl blocks._

<a id="f25-traits"></a>

### Traits

_No trait definitions._

<a id="f25-fns"></a>

### Free functions

13 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–17 | 10 | pub(super) | 1 | 1 | `clamp_char_boundary` | — |
| 19–27 | 9 | pub(super) | 2 | 3 | `rename_word_class` | — |
| 29–67 | 39 | pub(super) | 6 | 2 | `rename_word_range` | — |
| 69–83 | 15 | pub(crate) | 1 | 1 | `word_range_utf16` | The UTF-16 range of the word under `caret_utf16` in a one-line field's text. |
| 85–92 | 8 | pub(super) | 0 | 1 | `previous_char_boundary` | — |
| 94–100 | 7 | pub(super) | 0 | 1 | `next_char_boundary` | — |
| 102–123 | 22 | pub(super) | 2 | 2 | `editor_platform_replacement_range` | Resolve GPUI's platform replacement range without letting a collapsed native range discard an |
| 125–132 | 8 | pub(super) | 1 | 3 | `editor_selection_anchor_offset` | — |
| 134–143 | 10 | pub(super) | 0 | 2 | `editor_current_selection_range` | — |
| 145–168 | 24 | pub(super) | 3 | 2 | `editor_source_offset_from_utf16` | — |
| 170–177 | 8 | pub(super) | 0 | 0 | `editor_source_range_from_utf16` | — |
| 179–187 | 9 | pub(super) | 0 | 0 | `editor_utf16_range_from_source` | — |
| 189–208 | 20 | pub(crate) | 4 | 4 | `utf8_offset_for_utf16_in_str` | — |

<a id="f25-types"></a>

### Types

_No type definitions._

<a id="f25-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f25-mods"></a>

### Modules

_No modules._

<a id="f25-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f25-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f25-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 29–67 | 39 | pub(super) | — | 6 | 2 | `rename_word_range` | — |
| 145–168 | 24 | pub(super) | — | 3 | 2 | `editor_source_offset_from_utf16` | — |
| 102–123 | 22 | pub(super) | — | 2 | 2 | `editor_platform_replacement_range` | — |
| 189–208 | 20 | pub(crate) | — | 4 | 4 | `utf8_offset_for_utf16_in_str` | — |
| 69–83 | 15 | pub(crate) | — | 1 | 1 | `word_range_utf16` | — |
| 8–17 | 10 | pub(super) | — | 1 | 1 | `clamp_char_boundary` | — |
| 134–143 | 10 | pub(super) | — | 0 | 2 | `editor_current_selection_range` | — |
| 19–27 | 9 | pub(super) | — | 2 | 3 | `rename_word_class` | — |
| 179–187 | 9 | pub(super) | — | 0 | 0 | `editor_utf16_range_from_source` | — |
| 85–92 | 8 | pub(super) | — | 0 | 1 | `previous_char_boundary` | — |
| 125–132 | 8 | pub(super) | — | 1 | 3 | `editor_selection_anchor_offset` | — |
| 170–177 | 8 | pub(super) | — | 0 | 0 | `editor_source_range_from_utf16` | — |
| 94–100 | 7 | pub(super) | — | 0 | 1 | `next_char_boundary` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 189–208 | 20 | 4 | 4 | `utf8_offset_for_utf16_in_str` | — |
| 19–27 | 9 | 3 | 2 | `rename_word_class` | — |
| 125–132 | 8 | 3 | 1 | `editor_selection_anchor_offset` | — |
| 29–67 | 39 | 2 | 6 | `rename_word_range` | — |
| 145–168 | 24 | 2 | 3 | `editor_source_offset_from_utf16` | — |
| 102–123 | 22 | 2 | 2 | `editor_platform_replacement_range` | — |
| 134–143 | 10 | 2 | 0 | `editor_current_selection_range` | — |
| 69–83 | 15 | 1 | 1 | `word_range_utf16` | — |
| 8–17 | 10 | 1 | 1 | `clamp_char_boundary` | — |
| 85–92 | 8 | 1 | 0 | `previous_char_boundary` | — |
| 94–100 | 7 | 1 | 0 | `next_char_boundary` | — |
| 179–187 | 9 | 0 | 0 | `editor_utf16_range_from_source` | — |
| 170–177 | 8 | 0 | 0 | `editor_source_range_from_utf16` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 29–67 | 39 | 6 | 7 | 2 | `rename_word_range` | — |
| 189–208 | 20 | 4 | 5 | 4 | `utf8_offset_for_utf16_in_str` | — |
| 145–168 | 24 | 3 | 4 | 2 | `editor_source_offset_from_utf16` | — |
| 102–123 | 22 | 2 | 3 | 2 | `editor_platform_replacement_range` | — |
| 19–27 | 9 | 2 | 3 | 3 | `rename_word_class` | — |
| 69–83 | 15 | 1 | 2 | 1 | `word_range_utf16` | — |
| 8–17 | 10 | 1 | 2 | 1 | `clamp_char_boundary` | — |
| 125–132 | 8 | 1 | 2 | 3 | `editor_selection_anchor_offset` | — |
| 134–143 | 10 | 0 | 1 | 2 | `editor_current_selection_range` | — |
| 179–187 | 9 | 0 | 1 | 0 | `editor_utf16_range_from_source` | — |
| 85–92 | 8 | 0 | 1 | 1 | `previous_char_boundary` | — |
| 170–177 | 8 | 0 | 1 | 0 | `editor_source_range_from_utf16` | — |
| 94–100 | 7 | 0 | 1 | 1 | `next_char_boundary` | — |

<a id="f25-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

13 node(s), 11 resolved edge(s). 60 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `clamp_char_boundary` | 8 | fn | 3 | `rename_word_range`, `previous_char_boundary`, `next_char_boundary` |

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 2 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `editor_selection_anchor_offset` | fn | 125–132 | pub(super) | — |
| `editor_utf16_range_from_source` | fn | 179–187 | pub(super) | — |

</details>

<a id="f25-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 7 | 8–208 | 108 | 51.9% | `clamp_char_boundary`, `rename_word_class`, `rename_word_range`, `word_range_utf16` |
| 4 | 102–177 | 64 | 30.8% | `editor_platform_replacement_range`, `editor_current_selection_range`, `editor_source_offset_from_utf16`, `editor_source_range_from_utf16` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 7 items**

- `clamp_char_boundary` — 8–17
- `rename_word_class` — 19–27
- `rename_word_range` — 29–67
- `word_range_utf16` — 69–83
- `previous_char_boundary` — 85–92
- `next_char_boundary` — 94–100
- `utf8_offset_for_utf16_in_str` — 189–208

**Cluster 2 — 4 items**

- `editor_platform_replacement_range` — 102–123
- `editor_current_selection_range` — 134–143
- `editor_source_offset_from_utf16` — 145–168
- `editor_source_range_from_utf16` — 170–177

</details>

<a id="f25-docs"></a>

### Documentation coverage

2 / 13 (15.4%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 13 | 2 | 15.4% | 10 |

**Non-private items with no doc comment** — 11 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–17 | pub(super) | fn | `clamp_char_boundary` | — |
| 19–27 | pub(super) | fn | `rename_word_class` | — |
| 29–67 | pub(super) | fn | `rename_word_range` | — |
| 85–92 | pub(super) | fn | `previous_char_boundary` | — |
| 94–100 | pub(super) | fn | `next_char_boundary` | — |
| 125–132 | pub(super) | fn | `editor_selection_anchor_offset` | — |
| 134–143 | pub(super) | fn | `editor_current_selection_range` | — |
| 145–168 | pub(super) | fn | `editor_source_offset_from_utf16` | — |
| 170–177 | pub(super) | fn | `editor_source_range_from_utf16` | — |
| 179–187 | pub(super) | fn | `editor_utf16_range_from_source` | — |
| 189–208 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | — |

<a id="f25-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–17 | pub(super) | fn | `clamp_char_boundary` | `pub(super) fn clamp_char_boundary(text: &str, cursor: usize) -> usize` |
| 19–27 | pub(super) | fn | `rename_word_class` | `pub(super) fn rename_word_class(ch: char) -> RenameWordClass` |
| 29–67 | pub(super) | fn | `rename_word_range` | `pub(super) fn rename_word_range(value: &str, cursor: usize) -> Range<usize>` |
| 69–83 | pub(crate) | fn | `word_range_utf16` | `pub(crate) fn word_range_utf16(value: &str, caret_utf16: usize) -> Range<usize>` |
| 85–92 | pub(super) | fn | `previous_char_boundary` | `pub(super) fn previous_char_boundary(text: &str, cursor: usize) -> usize` |
| 94–100 | pub(super) | fn | `next_char_boundary` | `pub(super) fn next_char_boundary(text: &str, cursor: usize) -> usize` |
| 102–123 | pub(super) | fn | `editor_platform_replacement_range` | `pub(super) fn editor_platform_replacement_range(editor: &EditorAdapter, requested_utf16: Option<&Range<usize>>, ime_mar…` |
| 125–132 | pub(super) | fn | `editor_selection_anchor_offset` | `pub(super) fn editor_selection_anchor_offset(document: &Document) -> Option<usize>` |
| 134–143 | pub(super) | fn | `editor_current_selection_range` | `pub(super) fn editor_current_selection_range(editor: &EditorAdapter) -> Range<usize>` |
| 145–168 | pub(super) | fn | `editor_source_offset_from_utf16` | `pub(super) fn editor_source_offset_from_utf16(editor: &EditorAdapter, utf16: usize, prefer_after: bool) -> Option<Sourc…` |
| 170–177 | pub(super) | fn | `editor_source_range_from_utf16` | `pub(super) fn editor_source_range_from_utf16(editor: &EditorAdapter, range: &Range<usize>) -> Option<Range<usize>>` |
| 179–187 | pub(super) | fn | `editor_utf16_range_from_source` | `pub(super) fn editor_utf16_range_from_source(editor: &EditorAdapter, range: Range<SourceOffset>) -> Option<Range<usize>>` |
| 189–208 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | `pub(crate) fn utf8_offset_for_utf16_in_str(text: &str, utf16: usize, prefer_after: bool) -> usize` |

<a id="f25-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f25-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f25-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 14 | 6.7% |
| Comment | 18 | 8.7% |
| Code | 176 | 84.6% |
| Total | 208 | 100% |

- Inside a top-level item (attributes and doc comments included): **194** (93.3%)
- Outside every top-level item: **14** — 14 blank, 0 comment, 0 code

<a id="f25-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **11 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f25-docs)

3. **`clamp_char_boundary` is called from 3 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

<a id="f25-index"></a>

### Index A–Z

Every item, alphabetically. 18 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use text_utf16::*…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use text_utf16`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `clamp_char_boundary` | fn | 8–17 | 10 | pub(super) | — |
| `editor_current_selection_range` | fn | 134–143 | 10 | pub(super) | — |
| `editor_platform_replacement_range` | fn | 102–123 | 22 | pub(super) | — |
| `editor_selection_anchor_offset` | fn | 125–132 | 8 | pub(super) | — |
| `editor_source_offset_from_utf16` | fn | 145–168 | 24 | pub(super) | — |
| `editor_source_range_from_utf16` | fn | 170–177 | 8 | pub(super) | — |
| `editor_utf16_range_from_source` | fn | 179–187 | 9 | pub(super) | — |
| `next_char_boundary` | fn | 94–100 | 7 | pub(super) | — |
| `previous_char_boundary` | fn | 85–92 | 8 | pub(super) | — |
| `rename_word_class` | fn | 19–27 | 9 | pub(super) | — |
| `rename_word_range` | fn | 29–67 | 39 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `utf8_offset_for_utf16_in_str` | fn | 189–208 | 20 | pub(crate) | — |
| `word_range_utf16` | fn | 69–83 | 15 | pub(crate) | — |

</details>

<a id="f25-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/text_utf16.rs` -o `crates/app/src/ui/window/text_utf16.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f26"></a>

## File 27 — `crates/app/src/ui/window/ui_scale.rs`

<a id="f26-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 35 |
| Bytes | 1800 (1.8 KiB) |
| Top-level items | 9 |
| Items (nested included) | 9 |
| Functions & methods | 4 |
| Free functions | 4 — 4 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 2 / 4 (50.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `ui_text_scale` — 10 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f26-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 4 | 25 | 71.4% |
| use | 1 | 1 | 2.9% |
| module attr | 4 | 4 | 11.4% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 4 — `&self` 0, `&mut self` 0, `self` 0, no receiver 4, `async` 0
- **Visibility**: 0 `pub`, 4 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 2 / 4 (50.0%) of documentable items

<a id="f26-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use ui_scale::*;` in…  
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–17          10  fn            pub(super)   ui_text_scale                                                    
    19–21           3  fn            pub(super)   scaled_ui_text_px                                                
    23–26           4  fn            pub(super)   ui_text_px                                                       
    28–35           8  fn            pub(super)   ui_px                                                            
```

<a id="f26-impls"></a>

### Impls

_No impl blocks._

<a id="f26-traits"></a>

### Traits

_No trait definitions._

<a id="f26-fns"></a>

### Free functions

4 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–17 | 10 | pub(super) | 0 | 0 | `ui_text_scale` | The factor by which interface text grows for a given interface font size. |
| 19–21 | 3 | pub(super) | 0 | 0 | `scaled_ui_text_px` | — |
| 23–26 | 4 | pub(super) | 0 | 0 | `ui_text_px` | — |
| 28–35 | 8 | pub(super) | 0 | 0 | `ui_px` | A length in the same unit as `ui_text_px`: `base` at the interface font size's own scale, times the |

<a id="f26-types"></a>

### Types

_No type definitions._

<a id="f26-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f26-mods"></a>

### Modules

_No modules._

<a id="f26-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f26-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f26-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 8–17 | 10 | pub(super) | — | 0 | 0 | `ui_text_scale` | — |
| 28–35 | 8 | pub(super) | — | 0 | 0 | `ui_px` | — |
| 23–26 | 4 | pub(super) | — | 0 | 0 | `ui_text_px` | — |
| 19–21 | 3 | pub(super) | — | 0 | 0 | `scaled_ui_text_px` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 8–17 | 10 | 0 | 0 | `ui_text_scale` | — |
| 28–35 | 8 | 0 | 0 | `ui_px` | — |
| 23–26 | 4 | 0 | 0 | `ui_text_px` | — |
| 19–21 | 3 | 0 | 0 | `scaled_ui_text_px` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 8–17 | 10 | 0 | 1 | 0 | `ui_text_scale` | — |
| 28–35 | 8 | 0 | 1 | 0 | `ui_px` | — |
| 23–26 | 4 | 0 | 1 | 0 | `ui_text_px` | — |
| 19–21 | 3 | 0 | 1 | 0 | `scaled_ui_text_px` | — |

<a id="f26-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

4 node(s), 3 resolved edge(s). 1 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 0 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<a id="f26-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 4 | 8–35 | 25 | 71.4% | `ui_text_scale`, `scaled_ui_text_px`, `ui_text_px`, `ui_px` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 4 items**

- `ui_text_scale` — 8–17
- `scaled_ui_text_px` — 19–21
- `ui_text_px` — 23–26
- `ui_px` — 28–35

</details>

<a id="f26-docs"></a>

### Documentation coverage

2 / 4 (50.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 4 | 2 | 50.0% | 12 |

**Non-private items with no doc comment** — 2 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 19–21 | pub(super) | fn | `scaled_ui_text_px` | — |
| 23–26 | pub(super) | fn | `ui_text_px` | — |

<a id="f26-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–17 | pub(super) | fn | `ui_text_scale` | `pub(super) fn ui_text_scale(ui_font_size: f32) -> f32` |
| 19–21 | pub(super) | fn | `scaled_ui_text_px` | `pub(super) fn scaled_ui_text_px(ui_font_size: f32, base: f32) -> Pixels` |
| 23–26 | pub(super) | fn | `ui_text_px` | `pub(super) fn ui_text_px(settings: &AppSettings, base: f32) -> Pixels` |
| 28–35 | pub(super) | fn | `ui_px` | `pub(super) fn ui_px(settings: &AppSettings, base: f32) -> Pixels` |

<a id="f26-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f26-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f26-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 5 | 14.3% |
| Comment | 16 | 45.7% |
| Code | 14 | 40.0% |
| Total | 35 | 100% |

- Inside a top-level item (attributes and doc comments included): **30** (85.7%)
- Outside every top-level item: **5** — 5 blank, 0 comment, 0 code

<a id="f26-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **2 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f26-docs)

<a id="f26-index"></a>

### Index A–Z

Every item, alphabetically. 9 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use ui_scale::*;`…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use ui_scale`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `scaled_ui_text_px` | fn | 19–21 | 3 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `ui_px` | fn | 28–35 | 8 | pub(super) | — |
| `ui_text_px` | fn | 23–26 | 4 | pub(super) | — |
| `ui_text_scale` | fn | 8–17 | 10 | pub(super) | — |

</details>

<a id="f26-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/ui_scale.rs` -o `crates/app/src/ui/window/ui_scale.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

<a id="f27"></a>

## File 28 — `crates/app/src/ui/window/vault_paths.rs`

<a id="f27-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 59 |
| Bytes | 1783 (1.7 KiB) |
| Top-level items | 10 |
| Items (nested included) | 10 |
| Functions & methods | 5 |
| Free functions | 5 — 5 top-level, 0 declared inside a body |
| Impl blocks | 0 |
| Trait impls | 0 |
| Types | 0 |
| Traits | 0 |
| Tests | 0 in 0 test module(s) |
| Doc coverage | 0 / 5 (0.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 0 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 0 |
| Parsed from commit | `a36b80c` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `rename_target_relative_path` — 15 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

_None._

<a id="f27-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 5 | 48 | 81.4% |
| use | 1 | 1 | 1.7% |
| module attr | 4 | 4 | 6.8% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 5 — `&self` 0, `&mut self` 0, `self` 0, no receiver 5, `async` 0
- **Visibility**: 0 `pub`, 5 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 5 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 0 / 5 (0.0%) of documentable items

<a id="f27-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–1            1  module attr   —            //! Pure helpers moved out of `window.rs` in iteration 68 (plan… 
     2–2            1  module attr   —            //!                                                              
     3–3            1  module attr   —            //! Moved verbatim; `pub(super)` and the `use vault_paths::*;`…  
     4–4            1  module attr   —            //! unchanged.                                                   
     6–6            1  use           —            super::*                                                         
     8–10           3  fn            pub(super)   path_is_within                                                   
    12–26          15  fn            pub(super)   rename_target_relative_path                                      
    28–40          13  fn            pub(super)   watcher_echo_matches_known_rename                                
    42–53          12  fn            pub(super)   rewritten_relative_path                                          
    55–59           5  fn            pub(super)   is_markdown_path                                                 
```

<a id="f27-impls"></a>

### Impls

_No impl blocks._

<a id="f27-traits"></a>

### Traits

_No trait definitions._

<a id="f27-fns"></a>

### Free functions

5 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 8–10 | 3 | pub(super) | 0 | 0 | `path_is_within` | — |
| 12–26 | 15 | pub(super) | 1 | 2 | `rename_target_relative_path` | — |
| 28–40 | 13 | pub(super) | 0 | 1 | `watcher_echo_matches_known_rename` | — |
| 42–53 | 12 | pub(super) | 1 | 2 | `rewritten_relative_path` | — |
| 55–59 | 5 | pub(super) | 0 | 1 | `is_markdown_path` | — |

<a id="f27-types"></a>

### Types

_No type definitions._

<a id="f27-members"></a>

### Struct fields and enum variants

_No struct fields or enum variants._

<a id="f27-mods"></a>

### Modules

_No modules._

<a id="f27-consts"></a>

### Constants, statics, type aliases

_No constants, statics or type aliases._

<a id="f27-tests"></a>

### Tests

_No `#[test]` items and no `#[cfg(test)]` module._

<a id="f27-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 12–26 | 15 | pub(super) | — | 1 | 2 | `rename_target_relative_path` | — |
| 28–40 | 13 | pub(super) | — | 0 | 1 | `watcher_echo_matches_known_rename` | — |
| 42–53 | 12 | pub(super) | — | 1 | 2 | `rewritten_relative_path` | — |
| 55–59 | 5 | pub(super) | — | 0 | 1 | `is_markdown_path` | — |
| 8–10 | 3 | pub(super) | — | 0 | 0 | `path_is_within` | — |

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 12–26 | 15 | 2 | 1 | `rename_target_relative_path` | — |
| 42–53 | 12 | 2 | 1 | `rewritten_relative_path` | — |
| 28–40 | 13 | 1 | 0 | `watcher_echo_matches_known_rename` | — |
| 55–59 | 5 | 1 | 0 | `is_markdown_path` | — |
| 8–10 | 3 | 0 | 0 | `path_is_within` | — |

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 12–26 | 15 | 1 | 2 | 2 | `rename_target_relative_path` | — |
| 42–53 | 12 | 1 | 2 | 2 | `rewritten_relative_path` | — |
| 28–40 | 13 | 0 | 1 | 1 | `watcher_echo_matches_known_rename` | — |
| 55–59 | 5 | 0 | 1 | 1 | `is_markdown_path` | — |
| 8–10 | 3 | 0 | 1 | 0 | `path_is_within` | — |

<a id="f27-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

5 node(s), 0 resolved edge(s). 17 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

_None._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

_None._

**Isolated** — 5 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `path_is_within` | fn | 8–10 | pub(super) | — |
| `rename_target_relative_path` | fn | 12–26 | pub(super) | — |
| `watcher_echo_matches_known_rename` | fn | 28–40 | pub(super) | — |
| `rewritten_relative_path` | fn | 42–53 | pub(super) | — |
| `is_markdown_path` | fn | 55–59 | pub(super) | — |

</details>

<a id="f27-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

_No component of 4 or more items._

<a id="f27-docs"></a>

### Documentation coverage

0 / 5 (0.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 5 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 5 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 8–10 | pub(super) | fn | `path_is_within` | — |
| 12–26 | pub(super) | fn | `rename_target_relative_path` | — |
| 28–40 | pub(super) | fn | `watcher_echo_matches_known_rename` | — |
| 42–53 | pub(super) | fn | `rewritten_relative_path` | — |
| 55–59 | pub(super) | fn | `is_markdown_path` | — |

<a id="f27-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

_None._

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 8–10 | pub(super) | fn | `path_is_within` | `pub(super) fn path_is_within(path: &VaultRelativePath, parent: &VaultRelativePath) -> bool` |
| 12–26 | pub(super) | fn | `rename_target_relative_path` | `pub(super) fn rename_target_relative_path(source: &VaultRelativePath, new_stem: &str, is_file: bool) -> VaultRelativePa…` |
| 28–40 | pub(super) | fn | `watcher_echo_matches_known_rename` | `pub(super) fn watcher_echo_matches_known_rename(deltas: &[VaultDelta], from: &VaultRelativePath, to: &VaultRelativePath…` |
| 42–53 | pub(super) | fn | `rewritten_relative_path` | `pub(super) fn rewritten_relative_path(path: &VaultRelativePath, from: &VaultRelativePath, to: &VaultRelativePath) -> Op…` |
| 55–59 | pub(super) | fn | `is_markdown_path` | `pub(super) fn is_markdown_path(path: &inkvault_core::VaultRelativePath) -> bool` |

<a id="f27-imports"></a>

### Imports

1 `use` declaration(s) expanding to 1 imported path(s), from 1 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `super` | internal | 1 | 6–6 |

<details><summary>Every imported path</summary>

**`super`** — internal

- L6 — `super::*`

</details>

<a id="f27-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

0 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 0 in production code.

<a id="f27-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 6 | 10.2% |
| Comment | 4 | 6.8% |
| Code | 49 | 83.1% |
| Total | 59 | 100% |

- Inside a top-level item (attributes and doc comments included): **53** (89.8%)
- Outside every top-level item: **6** — 6 blank, 0 comment, 0 code

<a id="f27-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

2. **5 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f27-docs)

<a id="f27-index"></a>

### Index A–Z

Every item, alphabetically. 10 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `//!` | module attr | 2–2 | 1 | — | — |
| ``//! Moved verbatim; `pub(super)` and the `use vault_paths::…`` | module attr | 3–3 | 1 | — | ``//! Moved verbatim; `pub(super)` and the `use vault_paths`` |
| ``//! Pure helpers moved out of `window.rs` in iteration 68 (…`` | module attr | 1–1 | 1 | — | — |
| `//! unchanged.` | module attr | 4–4 | 1 | — | — |
| `is_markdown_path` | fn | 55–59 | 5 | pub(super) | — |
| `path_is_within` | fn | 8–10 | 3 | pub(super) | — |
| `rename_target_relative_path` | fn | 12–26 | 15 | pub(super) | — |
| `rewritten_relative_path` | fn | 42–53 | 12 | pub(super) | — |
| `super::*` | use | 6–6 | 1 | — | `super` |
| `watcher_echo_matches_known_rename` | fn | 28–40 | 13 | pub(super) | — |

</details>

<a id="f27-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/vault_paths.rs` -o `crates/app/src/ui/window/vault_paths.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

