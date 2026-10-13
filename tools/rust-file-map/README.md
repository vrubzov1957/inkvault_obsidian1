# rust-file-map

Build a navigable **map of a large Rust source file** — every item with its exact line
range, plus the statistics and the call structure you need to plan a refactor.

Built for the case where the file is too big to read: `crates/app/src/ui/window.rs` in this
repo is 41 947 lines with a single `impl` block of 27 978 lines. You cannot hold that in
your head, and you cannot grep your way to a safe seam. This tool parses the file and
writes the document you would have written by hand if you had a week.

## Why an AST and not a script of greps

A regex cannot tell a `fn` from a `fn` mentioned in a doc comment, cannot see a method
inside a nested `impl`, and cannot tell you that an item starts on line 158 because four
`//` comment lines precede it. `syn` parses the whole grammar, so:

- **nothing is missed** — every item of every kind, including ones nested inside a
  function body;
- **every line number is exact** — taken from the token spans, not from counting braces;
- **the output is complete** — no "this pattern was not anticipated" gaps.

## Usage

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- <FILE.rs> [<FILE.rs> ...]
```

| Flag | Meaning |
|---|---|
| `-o, --out <FILE>` | Write the document to `FILE` instead of stdout |
| `--title <TEXT>` | Document title (default `Rust file map`) |
| `--max-rows <N>` | Row cap for the **ranking/analysis** tables; `0` = unlimited (default `40`) |
| `--docs` | Append the full text of every doc comment |
| `--no-graph` | Skip the call-graph and extraction-cluster sections |
| `--as <COMMAND>` | Record `COMMAND` in the "how to regenerate" section instead of this process's argv |

The structural tables — impls, free functions, types, fields, modules, constants, the
line-range map and the A–Z index — are **always complete**. `--max-rows` only shortens the
ranked analysis tables, so raising it never loses part of the map.

Several files at once produce an aggregate view followed by one section per file.

## What the document contains

| Section | What it answers |
|---|---|
| Overview | size, item counts, doc coverage, test count, largest container, commit + dirty state |
| Summary by kind | how many of each kind, and how many lines each kind owns |
| Line-range map | the backbone: every top-level item in file order, with a link to its table |
| Impls | per-`impl` summary, then every method with receiver, branches, nesting, doc |
| Traits | trait definitions with their required and provided items |
| Free functions | top-level helpers — the easiest extraction targets |
| Types | structs/enums/unions/traits with member counts and derives |
| Struct fields and enum variants | every field and variant with its type and line |
| Modules | module contents, including `#[cfg(test)]` modules |
| Constants, statics, type aliases | values and aliases with their types |
| Tests | test items, per-module totals, `#[ignore]` flags |
| Function metrics | longest / deepest / most branchy / most `.unwrap()` |
| Call graph | internal hubs, widest fan-out, isolated items, name collisions |
| Extraction clusters | weakly connected components, and the name-prefix line budget of the biggest impl |
| Documentation coverage | coverage per kind, and the non-private items with no doc comment |
| Visibility surface | `pub` and `pub(crate)` items with signatures |
| Imports | imported paths grouped by root, classified std / external / internal |
| Unsafe, panics and unwraps | every `unsafe`, panic-capable macro site, and unwrap |
| Line budget | blank / comment / code, lines inside vs outside items, unattributed comments |
| Refactoring recommendations | ranked, threshold-driven, each pointing at line numbers |
| Index A–Z | every item, alphabetically |
| Doc comments (full text) | with `--docs`: the reasoning that a move would otherwise lose |
| How to regenerate | the exact command |

## What it does *not* do

- **No type resolution.** The call graph is name-level. `self.foo(..)` becomes an edge only
  to a *method* named `foo`; `foo(..)` and `Self::foo` to a free or associated function;
  and a call on any other receiver (`x.foo(..)`) draws **no edge at all**, because which
  type it lands on cannot be known. That last rule is what stops a `len` defined in the
  file from appearing to be called 165 times when every one of those calls is `Vec::len`.
- **Names defined more than once are reported, not resolved.** In-degree is withheld from
  ambiguous names, because "called by 82 items" would describe the name, not the function.
  A `#[cfg]`-gated pair is recognised as one function per target, not as a collision.
- **`Br` and `Dep` are syntactic.** Branch count is `if` + `match` arms + loops; nesting
  depth counts block-introducing expressions. Neither is a claim about runtime cost.
- **Doc coverage counts `///`.** A `//` block directly above an item is that item's
  de-facto doc comment but is not an attribute, so it is listed separately under the line
  budget — that is exactly the comment a move would leave behind.

## Using it in another project

The crate is standalone: it declares an empty `[workspace]` table, so it never joins the
host workspace's dependency graph or its `Cargo.lock`. Copy the directory anywhere and run
`cargo run -- <file>`; its only dependencies are `syn`, `quote` and `proc-macro2`.

## Tests

```sh
cargo test --manifest-path tools/rust-file-map/Cargo.toml
```

The suite parses a fixture containing one of every construct and asserts the properties the
tool promises — that every link resolves to an emitted anchor, that the line-range map has
exactly one row per top-level item, that spans are sane, that `x.len()` does not become an
edge while `self.label()` does, that `Self::new(..)` stays inside its own type, and that two
runs produce byte-identical output.
