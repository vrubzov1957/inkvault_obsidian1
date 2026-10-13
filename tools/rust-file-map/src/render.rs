//! Markdown rendering of a [`FileMap`].
//!
//! Every section is a function in [`SECTIONS`], and the table of contents is built from
//! that same table, so the two cannot drift apart. Section headings carry an explicit
//! `<a id="…">` anchor instead of relying on a slugger: the ids are the ones the
//! line-range map links to, and they stay correct whatever a host decides to do with
//! backticks, en-dashes and parentheses in a heading.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::graph::Graph;
use crate::model::{Entry, FileMap, Kind};
use crate::pretty;

/// Knobs, all overridable from the command line.
#[derive(Clone, Debug)]
pub struct Options {
    /// Row cap for ranking/analysis tables. `0` means unlimited. Structural tables
    /// (impls, free functions, types, modules) are never capped — they are the map.
    pub max_rows: usize,
    /// Emit the full doc-comment appendix.
    pub docs: bool,
    /// Emit the call-graph and cluster sections.
    pub graph: bool,
    pub thresholds: Thresholds,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            max_rows: 40,
            docs: false,
            graph: true,
            thresholds: Thresholds::default(),
        }
    }
}

/// When a size becomes worth a recommendation. Documented so a reader can disagree.
#[derive(Clone, Debug)]
pub struct Thresholds {
    /// A file this long is hard to navigate.
    pub big_file: usize,
    /// An impl block with this many methods is an extraction candidate.
    pub big_impl_methods: usize,
    /// An impl block this long is an extraction candidate.
    pub big_impl_lines: usize,
    /// A function this long is an extraction candidate.
    pub big_fn: usize,
    /// Nesting depth at which a function stops being readable.
    pub deep_fn: usize,
    /// Branch count at which a function stops being testable.
    pub branchy_fn: usize,
    /// Distinct internal callers that make a function an interface.
    pub hub_callers: usize,
    /// Distinct internal callees that make a function an orchestrator.
    pub fan_out: usize,
    /// Component size worth reporting as a cluster.
    pub cluster: usize,
}

impl Default for Thresholds {
    fn default() -> Thresholds {
        Thresholds {
            big_file: 2_000,
            big_impl_methods: 60,
            big_impl_lines: 1_500,
            big_fn: 200,
            deep_fn: 6,
            branchy_fn: 40,
            hub_callers: 3,
            fan_out: 10,
            cluster: 4,
        }
    }
}

type SectionFn = fn(&mut String, &Ctx);

const SECTIONS: &[(&str, &str, SectionFn)] = &[
    ("overview", "Overview", sec_overview),
    ("summary", "Summary by kind", sec_summary),
    ("lines", "Line-range map (top level)", sec_lines),
    ("impls", "Impls", sec_impls),
    ("traits", "Traits", sec_traits),
    ("fns", "Free functions", sec_fns),
    ("types", "Types", sec_types),
    ("members", "Struct fields and enum variants", sec_members),
    ("mods", "Modules", sec_mods),
    ("consts", "Constants, statics, type aliases", sec_consts),
    ("tests", "Tests", sec_tests),
    ("metrics", "Function metrics", sec_metrics),
    ("graph", "Call graph", sec_graph),
    ("clusters", "Extraction clusters", sec_clusters),
    ("docs", "Documentation coverage", sec_docs),
    ("pub", "Visibility surface", sec_pub),
    ("imports", "Imports", sec_imports),
    ("audit", "Unsafe, panics and unwraps", sec_audit),
    ("budget", "Line budget", sec_budget),
    ("recs", "Refactoring recommendations", sec_recs),
    ("index", "Index A–Z", sec_index),
    ("doccorpus", "Doc comments (full text)", sec_doccorpus),
    ("regen", "How to regenerate", sec_regen),
];

fn visible(opts: &Options) -> Vec<(&'static str, &'static str, SectionFn)> {
    SECTIONS
        .iter()
        .copied()
        .filter(|(slug, _, _)| match *slug {
            "doccorpus" => opts.docs,
            "graph" | "clusters" => opts.graph,
            _ => true,
        })
        .collect()
}

struct Ctx<'a> {
    map: &'a FileMap,
    opts: &'a Options,
    argv: &'a str,
    prefix: String,
}

impl Ctx<'_> {
    fn id(&self, slug: &str) -> String {
        format!("{}-{slug}", self.prefix)
    }

    fn link(&self, slug: &str) -> String {
        format!("#{}-{slug}", self.prefix)
    }

    /// A stable anchor for a container heading: the prefix plus its first line.
    fn item_anchor(&self, e: &Entry) -> String {
        format!("{}-at-{}", self.prefix, e.start)
    }
}

// ------------------------------------------------------------------ entry point

pub fn render(files: &[FileMap], opts: &Options, argv: &str, title: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {title}\n");
    let _ = writeln!(
        out,
        "Generated from the parsed syntax tree, not by reading the file. Every line number\n\
         is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with\n\
         the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.\n"
    );
    let _ = writeln!(out, "```text\n{argv}\n```\n");

    legend(&mut out);

    let _ = writeln!(out, "<a id=\"contents\"></a>\n");
    let _ = writeln!(out, "## Contents\n");
    let _ = writeln!(out, "- [How to read this document](#how-to-read)");
    let _ = writeln!(out, "- [Files](#files)");
    let _ = writeln!(out, "- [Aggregate](#aggregate)");
    for (index, map) in files.iter().enumerate() {
        let _ = writeln!(
            out,
            "- [File {} — {}](#f{index})",
            index + 1,
            pretty::code(&map.path)
        );
        for (slug, section_title, _) in visible(opts) {
            let _ = writeln!(out, "  - [{section_title}](#f{index}-{slug})");
        }
    }
    let _ = writeln!(out);

    files_table(&mut out, files);
    aggregate_table(&mut out, files);

    for (index, map) in files.iter().enumerate() {
        let ctx = Ctx {
            map,
            opts,
            argv,
            prefix: format!("f{index}"),
        };
        let _ = writeln!(out, "<a id=\"f{index}\"></a>\n");
        let _ = writeln!(out, "## File {} — {}\n", index + 1, pretty::code(&map.path));
        for (slug, section_title, section) in visible(opts) {
            let _ = writeln!(out, "<a id=\"{}\"></a>\n", ctx.id(slug));
            let _ = writeln!(out, "### {section_title}\n");
            section(&mut out, &ctx);
        }
    }

    out
}

fn legend(out: &mut String) {
    let _ = writeln!(out, "<a id=\"how-to-read\"></a>\n");
    let _ = writeln!(out, "## How to read this document\n");
    let _ = writeln!(out, "| Field | Meaning |");
    let _ = writeln!(out, "|---|---|");
    for (field, meaning) in [
        ("Lines", "first–last line of the item, attributes and doc comments included"),
        ("Len", "lines spanned (`end - start + 1`) — a big number is a big block, not necessarily big logic"),
        ("Vis", "`pub`, `pub(crate)`, `pub(super)`, `pub(in …)`; `—` is private"),
        ("Recv", "receiver: `&self`, `&mut self`, `self`; `—` is an associated or free function"),
        ("Br", "branch count: `if` + `match` arms + loops. The crude cyclomatic numerator"),
        ("Dep", "deepest nesting of block-introducing expressions (if/match/loop/closure/unsafe)"),
        ("Doc", "first line of the doc comment, or the `cfg`/`test`/`unsafe` markers"),
        ("Calls", "name-level call edges. No type resolution — see the caveat in the call-graph section"),
    ] {
        let _ = writeln!(out, "| **{field}** | {meaning} |");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Counts are syntactic. `Br` and `Dep` are measured over the body with `syn`'s visitor and\n\
         are not a claim about runtime cost; a function with a high `Br` is hard to test, one with a\n\
         high `Dep` is hard to read.\n"
    );
}

fn files_table(out: &mut String, files: &[FileMap]) {
    let _ = writeln!(out, "<a id=\"files\"></a>\n");
    let _ = writeln!(out, "## Files\n");
    let rows: Vec<Vec<String>> = files
        .iter()
        .map(|map| {
            let all = map.all();
            vec![
                pretty::code(&map.path),
                map.lines.to_string(),
                map.roots.len().to_string(),
                all.len().to_string(),
                all.iter().filter(|e| e.kind.is_fn()).count().to_string(),
                all.iter().filter(|e| e.is_test()).count().to_string(),
                all.iter()
                    .filter(|e| e.vis.is_exported())
                    .count()
                    .to_string(),
                format!(
                    "{}{}",
                    pretty::code(&map.commit),
                    if map.dirty { " (dirty)" } else { "" }
                ),
            ]
        })
        .collect();
    table(
        out,
        &[
            "File",
            "Lines",
            "Top items",
            "Items",
            "Fns",
            "Tests",
            "Non-private",
            "Commit",
        ],
        &[
            Align::L,
            Align::R,
            Align::R,
            Align::R,
            Align::R,
            Align::R,
            Align::R,
            Align::L,
        ],
        &rows,
    );
}

fn aggregate_table(out: &mut String, files: &[FileMap]) {
    let _ = writeln!(out, "<a id=\"aggregate\"></a>\n");
    let _ = writeln!(out, "## Aggregate\n");
    if files.len() < 2 {
        let _ = writeln!(
            out,
            "_One file — see [Summary by kind](#f0-summary) below._\n"
        );
        return;
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    for kind in Kind::ALL {
        let count: usize = files.iter().map(|f| f.count(*kind)).sum();
        if count == 0 {
            continue;
        }
        let lines: usize = files
            .iter()
            .flat_map(|f| f.of_kind(*kind))
            .map(|e| e.lines())
            .sum();
        rows.push(vec![
            kind.as_str().to_owned(),
            count.to_string(),
            lines.to_string(),
        ]);
    }
    table(
        out,
        &["Kind", "Count", "Lines"],
        &[Align::L, Align::R, Align::R],
        &rows,
    );
}

// ------------------------------------------------------------------ sections

fn sec_overview(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let functions = all.iter().filter(|e| e.kind.is_fn()).count();
    let tests = test_items(&all);
    let test_mods = test_modules(&all).len();
    let documented = all
        .iter()
        .filter(|e| is_docable(e) && e.attrs.documented())
        .count();
    let docable = all.iter().filter(|e| is_docable(e)).count();
    let unsafe_fns = all
        .iter()
        .filter(|e| e.kind.is_fn() && e.attrs.is_unsafe)
        .count();
    let unsafe_blocks: usize = all
        .iter()
        .filter(|e| e.kind.is_fn())
        .map(|e| e.metrics.unsafe_sites.len())
        .sum();
    let mut panic_production = 0usize;
    let mut panic_tests = 0usize;
    let mut todos = 0usize;
    for e in all.iter().filter(|e| e.kind.is_fn()) {
        for site in &e.metrics.panic_sites {
            if e.is_test() {
                panic_tests += 1;
            } else {
                panic_production += 1;
            }
            if site.label.starts_with("todo") || site.label.starts_with("unimplemented") {
                todos += 1;
            }
        }
    }
    let deepest = all.iter().map(|e| e.depth).max().unwrap_or(0);
    let widest = all.iter().max_by_key(|e| e.lines());
    let free_total = map.count(Kind::Fn);
    let free_top = map.roots.iter().filter(|e| e.kind == Kind::Fn).count();

    let mut rows: Vec<Vec<String>> = vec![
        kv("Lines", map.lines.to_string()),
        kv(
            "Bytes",
            format!("{} ({:.1} KiB)", map.bytes, map.bytes as f64 / 1024.0),
        ),
        kv("Top-level items", map.roots.len().to_string()),
        kv("Items (nested included)", all.len().to_string()),
        kv("Functions & methods", functions.to_string()),
        kv(
            "Free functions",
            format!(
                "{free_total} — {free_top} top-level, {} declared inside a body",
                free_total - free_top
            ),
        ),
        kv("Impl blocks", map.count(Kind::Impl).to_string()),
        kv("Trait impls", map.count(Kind::TraitImpl).to_string()),
        kv(
            "Types",
            (map.count(Kind::Struct) + map.count(Kind::Enum) + map.count(Kind::Union)).to_string(),
        ),
        kv("Traits", map.count(Kind::Trait).to_string()),
        kv(
            "Tests",
            format!("{} in {} test module(s)", tests.len(), test_mods),
        ),
        kv(
            "Doc coverage",
            format!(
                "{} / {} ({})",
                documented,
                docable,
                pct(documented, docable)
            ),
        ),
        kv(
            "Unsafe",
            format!("{unsafe_fns} fn(s), {unsafe_blocks} block(s)"),
        ),
        kv(
            "Panic sites",
            format!("{panic_production} in production code, {panic_tests} in tests ({todos} todo)"),
        ),
        kv("Deepest item nesting", deepest.to_string()),
        kv("Parsed from commit", pretty::code(&map.commit)),
        kv(
            "Working tree",
            if map.dirty {
                "dirty — the map describes the working copy, not the commit".to_owned()
            } else {
                "clean".to_owned()
            },
        ),
    ];
    if let Some(widest) = widest {
        rows.push(kv(
            "Largest item",
            format!("{} — {} lines", pretty::code(&widest.path), widest.lines()),
        ));
    }
    table(out, &["Metric", "Value"], &[Align::L, Align::L], &rows);

    let _ = writeln!(
        out,
        "**Largest containers** (impls, modules, traits, types — anything that holds items)\n"
    );
    let mut containers: Vec<&Entry> = all
        .iter()
        .copied()
        .filter(|e| e.kind.is_impl() || e.kind.is_type() || e.kind == Kind::Mod)
        .collect();
    containers.sort_by_key(|e| std::cmp::Reverse(e.lines()));
    let shown = limited(&containers, 12);
    let rows: Vec<Vec<String>> = shown
        .iter()
        .map(|e| {
            vec![
                pretty::code(&e.name),
                e.kind.as_str().to_owned(),
                range(e),
                e.lines().to_string(),
                pct(e.lines(), map.lines),
                if e.kind.is_impl() || e.kind == Kind::Mod {
                    format!("{} items", e.children.len())
                } else {
                    format!("{} members", e.members.len())
                },
            ]
        })
        .collect();
    table(
        out,
        &["Container", "Kind", "Lines", "Len", "% file", "Members"],
        &[Align::L, Align::L, Align::L, Align::R, Align::R, Align::R],
        &rows,
    );
}

fn sec_summary(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for kind in Kind::ALL {
        let entries: Vec<&&Entry> = all.iter().filter(|e| e.kind == *kind).collect();
        if entries.is_empty() {
            continue;
        }
        let lines: usize = entries.iter().map(|e| e.lines()).sum();
        rows.push(vec![
            kind.as_str().to_owned(),
            entries.len().to_string(),
            lines.to_string(),
            pct(lines, map.lines),
        ]);
    }
    table(
        out,
        &["Kind", "Count", "Lines", "% file"],
        &[Align::L, Align::R, Align::R, Align::R],
        &rows,
    );
    let _ = writeln!(
        out,
        "Lines are summed per item's own span, so a container's lines are also counted in the\n\
         lines of the items it holds — the columns do not add up to the file size.\n"
    );

    let public = all.iter().filter(|e| e.vis.is_public()).count();
    let restricted = all.iter().filter(|e| e.vis.is_restricted()).count();
    let tests: Vec<&Entry> = test_items(&all);
    let test_lines: usize = tests.iter().map(|e| e.lines()).sum();
    let functions = all.iter().filter(|e| e.kind.is_fn()).count();
    let docable = all.iter().filter(|e| is_docable(e)).count();
    let documented = all
        .iter()
        .filter(|e| is_docable(e) && e.attrs.documented())
        .count();
    let mut self_methods = 0;
    let mut ref_methods = 0;
    let mut refmut_methods = 0;
    let mut assoc = 0;
    for e in all.iter().filter(|e| e.kind.is_fn()) {
        match e.recv {
            crate::model::Recv::Ref => ref_methods += 1,
            crate::model::Recv::RefMut => refmut_methods += 1,
            crate::model::Recv::Value => self_methods += 1,
            crate::model::Recv::None => assoc += 1,
        }
    }
    let asyncs = all.iter().filter(|e| e.attrs.is_async).count();
    let _ = writeln!(out, "- **Functions**: {functions} — `&self` {ref_methods}, `&mut self` {refmut_methods}, `self` {self_methods}, no receiver {assoc}, `async` {asyncs}");
    let _ = writeln!(out, "- **Visibility**: {public} `pub`, {restricted} restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), {} private", all.len() - public - restricted);
    let _ = writeln!(
        out,
        "- **Tests**: {} covering {test_lines} lines ({}) of the file",
        tests.len(),
        pct(test_lines, map.lines)
    );
    let _ = writeln!(
        out,
        "- **Documentation**: {documented} / {docable} ({}) of documentable items",
        pct(documented, docable)
    );
    let _ = writeln!(out);
}

fn sec_lines(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let _ = writeln!(
        out,
        "Everything in file order. `Len` includes the item's own attributes and doc comments.\n\
         `→` points at the matching table below.\n"
    );
    let _ = writeln!(out, "```text");
    for e in &map.roots {
        let link = if e.kind.is_impl() {
            format!("→ [impl](#{})", ctx.item_anchor(e))
        } else if e.kind == Kind::Mod && e.attrs.test {
            format!("→ [tests]({})", ctx.link("tests"))
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "{:>6}–{:<6} {:>7}  {:<13} {:<12} {:<64} {}",
            e.start,
            e.end,
            e.lines(),
            e.kind.as_str(),
            e.vis.display(),
            pretty::cut(&e.name, 64),
            link
        );
    }
    let _ = writeln!(out, "```");
    let _ = writeln!(out);
}

fn sec_impls(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let mut impls: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_impl()).collect();
    if impls.is_empty() {
        let _ = writeln!(out, "_No impl blocks._\n");
        return;
    }
    impls.sort_by_key(|e| e.start);

    let rows: Vec<Vec<String>> = impls
        .iter()
        .map(|e| {
            vec![
                format!("[{}](#{})", pretty::code(&e.name), ctx.item_anchor(e)),
                e.kind.as_str().to_owned(),
                range(e),
                e.lines().to_string(),
                pct(e.lines(), map.lines),
                e.children.len().to_string(),
                e.children
                    .iter()
                    .filter(|c| c.kind.is_fn())
                    .count()
                    .to_string(),
            ]
        })
        .collect();
    table(
        out,
        &["Impl", "Kind", "Lines", "Len", "% file", "Items", "Fns"],
        &[
            Align::L,
            Align::L,
            Align::L,
            Align::R,
            Align::R,
            Align::R,
            Align::R,
        ],
        &rows,
    );

    for e in impls {
        let _ = writeln!(out, "<a id=\"{}\"></a>\n", ctx.item_anchor(e));
        let _ = writeln!(
            out,
            "#### {} — lines {}–{} · {} lines · {} items\n",
            pretty::code(&e.name),
            e.start,
            e.end,
            e.lines(),
            e.children.len()
        );
        if let Some(doc) = e.attrs.summary(240) {
            let _ = writeln!(out, "> {}\n", cell(&doc));
        }
        if e.attrs.is_unsafe {
            let _ = writeln!(out, "`unsafe impl`.\n");
        }
        let mut markers: Vec<String> = Vec::new();
        for cfg in &e.attrs.cfg {
            markers.push(cfg.clone());
        }
        if !markers.is_empty() {
            let _ = writeln!(out, "{}", markers.join(" · "));
            let _ = writeln!(out);
        }
        if e.children.is_empty() {
            let _ = writeln!(out, "_No items._\n");
            continue;
        }
        let rows: Vec<Vec<String>> = e.children.iter().map(method_row).collect();
        table(
            out,
            &[
                "Lines",
                "Len",
                "Vis",
                "Recv",
                "Br",
                "Dep",
                "Name",
                "Doc / notes",
            ],
            &[
                Align::L,
                Align::R,
                Align::L,
                Align::L,
                Align::R,
                Align::R,
                Align::L,
                Align::L,
            ],
            &rows,
        );
    }
}

fn method_row(e: &Entry) -> Vec<String> {
    vec![
        range(e),
        e.lines().to_string(),
        e.vis.display().to_owned(),
        e.recv.display().to_owned(),
        if e.kind.is_fn() {
            e.metrics.branches().to_string()
        } else {
            "—".into()
        },
        if e.kind.is_fn() {
            e.metrics.max_depth.to_string()
        } else {
            "—".into()
        },
        pretty::code(&e.name),
        notes(e),
    ]
}

fn sec_traits(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let traits: Vec<&Entry> = map.of_kind(Kind::Trait);
    if traits.is_empty() {
        let _ = writeln!(out, "_No trait definitions._\n");
        return;
    }
    let rows: Vec<Vec<String>> = traits
        .iter()
        .map(|e| {
            vec![
                range(e),
                e.lines().to_string(),
                e.vis.display().to_owned(),
                pretty::code(&e.name),
                e.children.len().to_string(),
                e.attrs
                    .summary(110)
                    .map(|d| cell(&d))
                    .unwrap_or_else(|| "—".into()),
            ]
        })
        .collect();
    table(
        out,
        &["Lines", "Len", "Vis", "Trait", "Items", "Doc"],
        &[Align::L, Align::R, Align::L, Align::L, Align::R, Align::L],
        &rows,
    );
    for e in &traits {
        let _ = writeln!(
            out,
            "#### {} — lines {}–{}\n",
            pretty::code(&e.name),
            e.start,
            e.end
        );
        let _ = writeln!(out, "{}\n", pretty::code(&e.sig));
        if e.children.is_empty() {
            let _ = writeln!(out, "_No items._\n");
            continue;
        }
        let rows: Vec<Vec<String>> = e
            .children
            .iter()
            .map(|c| {
                vec![
                    range(c),
                    c.kind.as_str().to_owned(),
                    pretty::code(&c.name),
                    if c.sig.is_empty() {
                        "—".into()
                    } else {
                        pretty::code(&c.sig)
                    },
                    if c.metrics.is_measured() {
                        format!("{}", c.metrics.complexity())
                    } else {
                        "—".into()
                    },
                    notes(c),
                ]
            })
            .collect();
        table(
            out,
            &["Lines", "Kind", "Name", "Signature", "Cx", "Doc / notes"],
            &[Align::L, Align::L, Align::L, Align::L, Align::R, Align::L],
            &rows,
        );
    }
}

fn sec_fns(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let fns: Vec<&Entry> = map.of_kind(Kind::Fn);
    if fns.is_empty() {
        let _ = writeln!(out, "_No free functions._\n");
        return;
    }
    let _ = writeln!(
        out,
        "{} top-level `fn`s — helpers that belong to no type. They are the easiest extraction\n\
         targets and the easiest things to move into a module.\n",
        fns.len()
    );
    let rows: Vec<Vec<String>> = fns
        .iter()
        .map(|e| {
            vec![
                range(e),
                e.lines().to_string(),
                e.vis.display().to_owned(),
                e.metrics.branches().to_string(),
                e.metrics.max_depth.to_string(),
                pretty::code(&e.name),
                notes(e),
            ]
        })
        .collect();
    table(
        out,
        &["Lines", "Len", "Vis", "Br", "Dep", "Name", "Doc / notes"],
        &[
            Align::L,
            Align::R,
            Align::L,
            Align::R,
            Align::R,
            Align::L,
            Align::L,
        ],
        &rows,
    );
}

fn sec_types(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let types: Vec<&Entry> = map.all().into_iter().filter(|e| e.kind.is_type()).collect();
    if types.is_empty() {
        let _ = writeln!(out, "_No type definitions._\n");
        return;
    }
    let rows: Vec<Vec<String>> = types
        .iter()
        .map(|e| {
            vec![
                range(e),
                e.lines().to_string(),
                e.vis.display().to_owned(),
                e.kind.as_str().to_owned(),
                pretty::code(&e.name),
                e.members.len().to_string(),
                if e.attrs.derives.is_empty() {
                    "—".into()
                } else {
                    cell(&pretty::cut(&e.attrs.derives.join(", "), 60))
                },
                e.attrs
                    .summary(90)
                    .map(|d| cell(&d))
                    .unwrap_or_else(|| "—".into()),
            ]
        })
        .collect();
    table(
        out,
        &[
            "Lines", "Len", "Vis", "Kind", "Name", "Members", "Derives", "Doc",
        ],
        &[
            Align::L,
            Align::R,
            Align::L,
            Align::L,
            Align::L,
            Align::R,
            Align::L,
            Align::L,
        ],
        &rows,
    );
}

fn sec_members(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let mut rows: Vec<Vec<String>> = Vec::new();
    for e in map
        .all()
        .into_iter()
        .filter(|e| !e.members.is_empty() && e.kind != Kind::Use)
    {
        for m in &e.members {
            rows.push(vec![
                format!("{} {}", pretty::code(&e.name), e.kind.as_str()),
                m.kind.to_owned(),
                pretty::code(&m.name),
                if m.ty.is_empty() {
                    "—".into()
                } else {
                    pretty::code(&m.ty)
                },
                m.line.to_string(),
                m.vis.display().to_owned(),
                m.doc
                    .clone()
                    .map(|d| cell(&d))
                    .unwrap_or_else(|| "—".into()),
            ]);
        }
    }
    if rows.is_empty() {
        let _ = writeln!(out, "_No struct fields or enum variants._\n");
        return;
    }
    let _ = writeln!(
        out,
        "Every field and variant, in file order. A struct whose fields are only used together is\n\
         a candidate to move out whole; a struct read field-by-field across the file is the one\n\
         that keeps everything coupled.\n"
    );
    table(
        out,
        &["Owner", "Kind", "Name", "Type", "Line", "Vis", "Doc"],
        &[
            Align::L,
            Align::L,
            Align::L,
            Align::L,
            Align::R,
            Align::L,
            Align::L,
        ],
        &rows,
    );
}

fn sec_mods(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let mods: Vec<&Entry> = map.of_kind(Kind::Mod);
    if mods.is_empty() {
        let _ = writeln!(out, "_No modules._\n");
        return;
    }
    for m in &mods {
        let _ = writeln!(
            out,
            "#### `{}`{} — lines {}–{} · {} lines · {} items\n",
            m.name,
            if m.attrs.test { " (test module)" } else { "" },
            m.start,
            m.end,
            m.lines(),
            m.children.len()
        );
        if !m.attrs.cfg.is_empty() {
            let _ = writeln!(out, "{}\n", cell(&m.attrs.cfg.join(" · ")));
        }
        let mut inner: Vec<&Entry> = m.children.iter().collect();
        inner.sort_by_key(|e| e.start);
        if inner.is_empty() {
            let _ = writeln!(out, "_No items._\n");
            continue;
        }
        let rows: Vec<Vec<String>> = inner
            .iter()
            .map(|e| {
                vec![
                    range(e),
                    e.lines().to_string(),
                    e.kind.as_str().to_owned(),
                    pretty::code(&e.name),
                    if e.metrics.is_measured() {
                        e.metrics.complexity().to_string()
                    } else {
                        "—".into()
                    },
                    notes(e),
                ]
            })
            .collect();
        table(
            out,
            &["Lines", "Len", "Kind", "Name", "Cx", "Doc / notes"],
            &[Align::L, Align::R, Align::L, Align::L, Align::R, Align::L],
            &rows,
        );
    }
}

fn sec_consts(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let consts: Vec<&Entry> = map
        .all()
        .into_iter()
        .filter(|e| e.kind.is_value() || e.kind == Kind::TypeAlias)
        .collect();
    if consts.is_empty() {
        let _ = writeln!(out, "_No constants, statics or type aliases._\n");
        return;
    }
    let rows: Vec<Vec<String>> = consts
        .iter()
        .map(|e| {
            vec![
                range(e),
                e.vis.display().to_owned(),
                e.kind.as_str().to_owned(),
                pretty::code(&e.name),
                if e.sig.is_empty() {
                    "—".into()
                } else {
                    pretty::code(&e.sig)
                },
                e.attrs
                    .summary(90)
                    .map(|d| cell(&d))
                    .unwrap_or_else(|| "—".into()),
            ]
        })
        .collect();
    table(
        out,
        &["Lines", "Vis", "Kind", "Name", "Signature", "Doc"],
        &[Align::L, Align::L, Align::L, Align::L, Align::L, Align::L],
        &rows,
    );
}

fn sec_tests(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let tests: Vec<&Entry> = test_items(&all);
    let test_mods: Vec<&Entry> = test_modules(&all);

    if tests.is_empty() && test_mods.is_empty() {
        let _ = writeln!(out, "_No `#[test]` items and no `#[cfg(test)]` module._\n");
        return;
    }
    let lines: usize = tests.iter().map(|e| e.lines()).sum();
    let ignored = tests.iter().filter(|e| e.attrs.ignore).count();
    let _ = writeln!(
        out,
        "{} test item(s) over {lines} lines ({}) in {} test module(s){}.\n",
        tests.len(),
        pct(lines, map.lines),
        test_mods.len(),
        if ignored > 0 {
            format!("; {ignored} marked `#[ignore]`")
        } else {
            String::new()
        }
    );

    if !test_mods.is_empty() {
        let rows: Vec<Vec<String>> = test_mods
            .iter()
            .map(|m| {
                let own: Vec<&Entry> = m.children.iter().filter(|c| c.is_test()).collect();
                vec![
                    pretty::code(&m.name),
                    range(m),
                    m.lines().to_string(),
                    own.len().to_string(),
                    m.children.len().to_string(),
                ]
            })
            .collect();
        table(
            out,
            &["Test module", "Lines", "Len", "Tests", "Items"],
            &[Align::L, Align::L, Align::R, Align::R, Align::R],
            &rows,
        );
    }

    let rows: Vec<Vec<String>> = tests
        .iter()
        .map(|e| {
            vec![
                range(e),
                e.lines().to_string(),
                if e.parent().is_empty() {
                    "—".into()
                } else {
                    pretty::code(e.parent())
                },
                pretty::code(&e.name),
                if e.attrs.ignore {
                    "`#[ignore]`".into()
                } else {
                    "—".into()
                },
                e.attrs
                    .summary(120)
                    .map(|d| cell(&d))
                    .unwrap_or_else(|| "—".into()),
            ]
        })
        .collect();
    table(
        out,
        &["Lines", "Len", "Module", "Test", "Flags", "Doc"],
        &[Align::L, Align::R, Align::L, Align::L, Align::L, Align::L],
        &rows,
    );
}

fn sec_metrics(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let mut fns: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_fn()).collect();
    let cap = ctx.opts.max_rows;

    fns.sort_by_key(|e| std::cmp::Reverse(e.lines()));
    let shown = limited(&fns, cap);
    let _ = writeln!(out, "**Longest functions** — extraction candidates\n");
    table(
        out,
        &["Lines", "Len", "Vis", "Recv", "Br", "Dep", "Name", "Parent"],
        &[
            Align::L,
            Align::R,
            Align::L,
            Align::L,
            Align::R,
            Align::R,
            Align::L,
            Align::L,
        ],
        &shown
            .iter()
            .map(|e| {
                vec![
                    range(e),
                    e.lines().to_string(),
                    e.vis.display().to_owned(),
                    e.recv.display().to_owned(),
                    e.metrics.branches().to_string(),
                    e.metrics.max_depth.to_string(),
                    pretty::code(&e.name),
                    parent_label(e),
                ]
            })
            .collect(),
    );
    truncated(out, shown.len(), fns.len());

    fns.sort_by_key(|e| {
        (
            std::cmp::Reverse(e.metrics.max_depth),
            std::cmp::Reverse(e.lines()),
        )
    });
    let shown = limited(&fns, cap);
    let _ = writeln!(out, "**Deepest nesting** — readability\n");
    table(
        out,
        &["Lines", "Len", "Dep", "Br", "Name", "Parent"],
        &[Align::L, Align::R, Align::R, Align::R, Align::L, Align::L],
        &shown
            .iter()
            .map(|e| {
                vec![
                    range(e),
                    e.lines().to_string(),
                    e.metrics.max_depth.to_string(),
                    e.metrics.branches().to_string(),
                    pretty::code(&e.name),
                    parent_label(e),
                ]
            })
            .collect(),
    );
    truncated(out, shown.len(), fns.len());

    fns.sort_by_key(|e| {
        (
            std::cmp::Reverse(e.metrics.complexity()),
            std::cmp::Reverse(e.lines()),
        )
    });
    let shown = limited(&fns, cap);
    let _ = writeln!(out, "**Most branches** — testability (`Cx` is `1 + Br`)\n");
    table(
        out,
        &["Lines", "Len", "Br", "Cx", "Dep", "Name", "Parent"],
        &[
            Align::L,
            Align::R,
            Align::R,
            Align::R,
            Align::R,
            Align::L,
            Align::L,
        ],
        &shown
            .iter()
            .map(|e| {
                vec![
                    range(e),
                    e.lines().to_string(),
                    e.metrics.branches().to_string(),
                    e.metrics.complexity().to_string(),
                    e.metrics.max_depth.to_string(),
                    pretty::code(&e.name),
                    parent_label(e),
                ]
            })
            .collect(),
    );
    truncated(out, shown.len(), fns.len());

    let mut unwraps: Vec<&Entry> = fns
        .iter()
        .copied()
        .filter(|e| e.metrics.unwraps > 0)
        .collect();
    unwraps.sort_by_key(|e| std::cmp::Reverse(e.metrics.unwraps));
    let shown = limited(&unwraps, cap);
    if !shown.is_empty() {
        let _ = writeln!(out, "**`.unwrap()` / `.expect()` sites** — panic paths\n");
        table(
            out,
            &["Lines", "Len", "Sites", "Name", "Parent"],
            &[Align::L, Align::R, Align::R, Align::L, Align::L],
            &shown
                .iter()
                .map(|e| {
                    vec![
                        range(e),
                        e.lines().to_string(),
                        e.metrics.unwraps.to_string(),
                        pretty::code(&e.name),
                        parent_label(e),
                    ]
                })
                .collect(),
        );
        truncated(out, shown.len(), unwraps.len());
    }
}

fn sec_graph(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let graph = Graph::build(&all);
    let t = &ctx.opts.thresholds;
    let cap = ctx.opts.max_rows;

    let _ = writeln!(
        out,
        "Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`\n\
         may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A\n\
         call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on\n\
         needs type resolution — that is what stops `x.len()` from being attributed to a `len`\n\
         defined here. Trait methods called through the trait (`Render::render`) and items reached\n\
         from other modules draw no edge either.\n"
    );
    let unresolved: usize = all
        .iter()
        .filter(|e| e.kind.is_fn())
        .map(|e| e.metrics.calls_other.len())
        .sum();
    let _ = writeln!(
        out,
        "{} node(s), {} resolved edge(s). {unresolved} distinct call(s) on a receiver other than\n\
         `self` were seen and left unresolved.\n",
        graph.nodes.len(),
        graph.callees.iter().map(|c| c.len()).sum::<usize>()
    );

    let hubs = graph.hubs(t.hub_callers);
    let shown = limited(&hubs, cap);
    let _ = writeln!(
        out,
        "**Internal hubs** — called by at least {} distinct items; a signature change ripples\n",
        t.hub_callers
    );
    table(
        out,
        &["Name", "Line", "Kind", "Callers", "Called by (sample)"],
        &[Align::L, Align::R, Align::L, Align::R, Align::L],
        &shown
            .iter()
            .map(|&i| {
                let node = graph.nodes[i];
                let callers: Vec<String> = graph.callers[i]
                    .iter()
                    .take(5)
                    .map(|&c| pretty::code(&graph.nodes[c].name))
                    .collect();
                vec![
                    pretty::code(&node.name),
                    node.start.to_string(),
                    node.kind.as_str().to_owned(),
                    graph.in_degree(i).to_string(),
                    if callers.is_empty() {
                        "—".into()
                    } else {
                        callers.join(", ")
                    },
                ]
            })
            .collect(),
    );
    truncated(out, shown.len(), hubs.len());

    let ambiguous = graph.ambiguous_hubs(t.hub_callers);
    if !ambiguous.is_empty() {
        let names: Vec<String> = ambiguous
            .iter()
            .take(12)
            .map(|&i| pretty::code(&graph.nodes[i].name))
            .collect();
        let _ = writeln!(
            out,
            "_{} name(s) reached the caller threshold but are defined more than once ({}), so their\n\
             in-degree describes the name rather than any one function. They are listed under the\n\
             collisions below instead._\n",
            ambiguous.len(),
            names.join(", ")
        );
    }

    let orchestrators = graph.orchestrators(t.fan_out);
    let shown = limited(&orchestrators, cap);
    let _ = writeln!(
        out,
        "**Widest fan-out** — calls at least {} other items in this file; the orchestrators, and\n\
         the places where a missing seam shows\n",
        t.fan_out
    );
    table(
        out,
        &["Name", "Lines", "Len", "Callees", "Calls (sample)"],
        &[Align::L, Align::L, Align::R, Align::R, Align::L],
        &shown
            .iter()
            .map(|&i| {
                let node = graph.nodes[i];
                let callees: Vec<String> = graph.callees[i]
                    .iter()
                    .take(6)
                    .map(|c| pretty::code(c))
                    .collect();
                vec![
                    pretty::code(&node.name),
                    range(node),
                    node.lines().to_string(),
                    graph.out_degree(i).to_string(),
                    callees.join(", "),
                ]
            })
            .collect(),
    );
    truncated(out, shown.len(), orchestrators.len());

    let collisions = graph.collisions();
    if !collisions.is_empty() {
        let _ = writeln!(
            out,
            "**Name collisions** — the same name defined more than once. Every edge to an\n\
             `ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function\n\
             per target and is not.\n"
        );
        let shown = limited(&collisions, cap);
        table(
            out,
            &["Name", "Definitions", "Note", "Locations"],
            &[Align::L, Align::R, Align::L, Align::L],
            &shown
                .iter()
                .map(|(name, nodes)| {
                    vec![
                        pretty::code(name),
                        nodes.len().to_string(),
                        if graph.is_cfg_pair(name) {
                            "`cfg` alternatives".to_owned()
                        } else {
                            "ambiguous".to_owned()
                        },
                        nodes
                            .iter()
                            .map(|&i| {
                                let node = graph.nodes[i];
                                let owner = match node.parent() {
                                    "" => "(top level)".to_owned(),
                                    parent => parent.to_owned(),
                                };
                                format!("{owner}:{}", node.start)
                            })
                            .collect::<Vec<_>>()
                            .join(", "),
                    ]
                })
                .collect(),
        );
        truncated(out, shown.len(), collisions.len());
    }

    let isolated = graph.isolated();
    let _ = writeln!(
        out,
        "**Isolated** — {} item(s) with no edge in either direction: never called from this file and\n\
         calling nothing in it. Dead-code candidates, or entry points reached from outside (trait\n\
         dispatch, other modules, callbacks).\n",
        isolated.len()
    );
    if !isolated.is_empty() {
        let shown = limited(&isolated, cap);
        let _ = writeln!(out, "<details><summary>Show</summary>\n");
        let _ = writeln!(out, "| Name | Kind | Lines | Vis | Parent |");
        let _ = writeln!(out, "|---|---|---|---|---|");
        for &i in shown {
            let node = graph.nodes[i];
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                pretty::code(&node.name),
                node.kind.as_str(),
                range(node),
                node.vis.display(),
                parent_label(node)
            );
        }
        let _ = writeln!(out, "\n</details>\n");
        truncated(out, shown.len(), isolated.len());
    }
}

fn sec_clusters(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let graph = Graph::build(&all);
    let t = &ctx.opts.thresholds;

    let clusters = graph.clusters(t.cluster);
    let _ = writeln!(
        out,
        "Weakly connected components of the name-level call graph. A cluster is a set of items that\n\
         only talk to each other — the natural seam to cut. A single giant component is itself the\n\
         finding: nothing in the file is separable yet.\n"
    );
    if clusters.is_empty() {
        let _ = writeln!(out, "_No component of {} or more items._\n", t.cluster);
    } else {
        let shown = limited(&clusters, ctx.opts.max_rows);
        let rows: Vec<Vec<String>> = shown
            .iter()
            .map(|c| {
                let start = c.iter().map(|&i| graph.nodes[i].start).min().unwrap_or(0);
                let end = c.iter().map(|&i| graph.nodes[i].end).max().unwrap_or(0);
                let lines: usize = c.iter().map(|&i| graph.nodes[i].lines()).sum();
                vec![
                    c.len().to_string(),
                    format!("{start}–{end}"),
                    lines.to_string(),
                    pct(lines, map.lines),
                    c.iter()
                        .take(4)
                        .map(|&i| pretty::code(&graph.nodes[i].name))
                        .collect::<Vec<_>>()
                        .join(", "),
                ]
            })
            .collect();
        table(
            out,
            &["Items", "Span", "Lines", "% file", "Sample"],
            &[Align::R, Align::L, Align::R, Align::R, Align::L],
            &rows,
        );
        truncated(out, clusters.len().min(ctx.opts.max_rows), clusters.len());

        let _ = writeln!(out, "<details><summary>Cluster membership</summary>\n");
        for (index, c) in clusters.iter().take(10).enumerate() {
            let mut members: Vec<&Entry> = c.iter().map(|&i| graph.nodes[i]).collect();
            members.sort_by_key(|e| e.start);
            let _ = writeln!(out, "**Cluster {} — {} items**\n", index + 1, c.len());
            for m in members.iter().take(60) {
                let _ = writeln!(out, "- {} — {}", pretty::code(&m.name), range(m));
            }
            if members.len() > 60 {
                let _ = writeln!(out, "- _… and {} more_", members.len() - 60);
            }
            let _ = writeln!(out);
        }
        let _ = writeln!(out, "</details>\n");
    }

    // Name-prefix regions of the biggest impl: the cheapest honest view of how the
    // file's code is actually distributed.
    let mut impls: Vec<&Entry> = all
        .iter()
        .copied()
        .filter(|e| e.kind.is_impl() && e.children.len() >= 20)
        .collect();
    impls.sort_by_key(|e| std::cmp::Reverse(e.children.len()));
    for imp in impls {
        let mut groups: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
        for c in imp.children.iter().filter(|c| c.kind.is_fn()) {
            let prefix = c.name.split('_').next().unwrap_or(&c.name).to_owned();
            let slot = groups.entry(prefix).or_insert((0, 0, usize::MAX, 0));
            slot.0 += 1;
            slot.1 += c.lines();
            slot.2 = slot.2.min(c.start);
            slot.3 = slot.3.max(c.end);
        }
        let mut rows: Vec<(String, usize, usize, usize, usize)> = groups
            .into_iter()
            .map(|(k, (n, lines, start, end))| (k, n, lines, start, end))
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.2));
        let total: usize = rows.iter().map(|r| r.2).sum();
        let _ = writeln!(
            out,
            "**Name-prefix regions of `{}`** — the first `snake_case` word of each method name.\n\
             A cheap view of the themes the impl mixes; a prefix with many methods and many lines is\n\
             a module waiting to be extracted. Percentages are of the impl's method lines, not of its\n\
             whole span.\n",
            imp.name
        );
        table(
            out,
            &["Prefix", "Methods", "Lines", "% of methods", "Span"],
            &[Align::L, Align::R, Align::R, Align::R, Align::L],
            &rows
                .iter()
                .map(|(prefix, count, lines, start, end)| {
                    vec![
                        pretty::code(&format!("{prefix}_…")),
                        count.to_string(),
                        lines.to_string(),
                        pct(*lines, total),
                        format!("{start}–{end}"),
                    ]
                })
                .collect(),
        );
    }
}

fn sec_docs(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let docable: Vec<&&Entry> = all.iter().filter(|e| is_docable(e)).collect();
    let documented = docable.iter().filter(|e| e.attrs.documented()).count();
    let _ = writeln!(
        out,
        "{} / {} ({}) of documentable items carry a doc comment. `use`, module attributes and\n\
         unparsed items are excluded; struct fields and enum variants are counted separately, per\n\
         field.\n",
        documented,
        docable.len(),
        pct(documented, docable.len())
    );

    let mut rows: Vec<Vec<String>> = Vec::new();
    for kind in Kind::ALL {
        let entries: Vec<&&Entry> = all
            .iter()
            .filter(|e| e.kind == *kind && is_docable(e))
            .collect();
        if entries.is_empty() {
            continue;
        }
        let with = entries.iter().filter(|e| e.attrs.documented()).count();
        let doc_lines: usize = entries.iter().map(|e| e.attrs.doc_lines()).sum();
        rows.push(vec![
            kind.as_str().to_owned(),
            entries.len().to_string(),
            with.to_string(),
            pct(with, entries.len()),
            doc_lines.to_string(),
        ]);
    }
    table(
        out,
        &["Kind", "Items", "Documented", "Coverage", "Doc lines"],
        &[Align::L, Align::R, Align::R, Align::R, Align::R],
        &rows,
    );

    let undocumented_pub: Vec<&&Entry> = all
        .iter()
        .filter(|e| is_docable(e) && e.vis.is_exported() && !e.attrs.documented())
        .collect();
    let _ = writeln!(
        out,
        "**Non-private items with no doc comment** — {} of them\n",
        undocumented_pub.len()
    );
    if undocumented_pub.is_empty() {
        let _ = writeln!(out, "_None._\n");
    } else {
        let shown = limited(&undocumented_pub, ctx.opts.max_rows);
        table(
            out,
            &["Lines", "Vis", "Kind", "Name", "Parent"],
            &[Align::L, Align::L, Align::L, Align::L, Align::L],
            &shown
                .iter()
                .map(|e| {
                    vec![
                        range(e),
                        e.vis.display().to_owned(),
                        e.kind.as_str().to_owned(),
                        pretty::code(&e.name),
                        parent_label(e),
                    ]
                })
                .collect(),
        );
        truncated(out, shown.len(), undocumented_pub.len());
    }

    let mut impls: Vec<&Entry> = all
        .iter()
        .copied()
        .filter(|e| e.kind.is_impl() && e.children.len() >= 20)
        .collect();
    impls.sort_by_key(|e| std::cmp::Reverse(e.children.len()));
    for imp in impls {
        let fns: Vec<&Entry> = imp
            .children
            .iter()
            .filter(|c| c.kind.is_fn() && !c.attrs.documented())
            .collect();
        if fns.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "**Undocumented methods of `{}`** — {} of {} methods\n",
            imp.name,
            fns.len(),
            imp.children.iter().filter(|c| c.kind.is_fn()).count()
        );
        let shown = limited(&fns, ctx.opts.max_rows);
        let _ = writeln!(out, "<details><summary>Show</summary>\n");
        let _ = writeln!(out, "| Lines | Len | Name |");
        let _ = writeln!(out, "|---|---:|---|");
        for e in shown {
            let _ = writeln!(
                out,
                "| {} | {} | {} |",
                range(e),
                e.lines(),
                pretty::code(&e.name)
            );
        }
        let _ = writeln!(out, "\n</details>\n");
        truncated(out, shown.len(), fns.len());
    }
}

fn sec_pub(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let public: Vec<&&Entry> = all.iter().filter(|e| e.vis.is_public()).collect();
    let restricted: Vec<&&Entry> = all.iter().filter(|e| e.vis.is_restricted()).collect();

    let _ = writeln!(
        out,
        "`pub` — reachable from outside the crate. This is the file's contract with the rest of the\n\
         program; everything here is a change that can break a caller you cannot see.\n"
    );
    if public.is_empty() {
        let _ = writeln!(out, "_None._\n");
    } else {
        table(
            out,
            &["Lines", "Kind", "Name", "Signature", "Doc"],
            &[Align::L, Align::L, Align::L, Align::L, Align::L],
            &public
                .iter()
                .map(|e| {
                    vec![
                        range(e),
                        e.kind.as_str().to_owned(),
                        pretty::code(&e.name),
                        if e.sig.is_empty() {
                            "—".into()
                        } else {
                            pretty::code(&pretty::cut(&e.sig, 120))
                        },
                        e.attrs
                            .summary(90)
                            .map(|d| cell(&d))
                            .unwrap_or_else(|| "—".into()),
                    ]
                })
                .collect(),
        );
    }

    let _ = writeln!(
        out,
        "`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the\n\
         crate.\n"
    );
    if restricted.is_empty() {
        let _ = writeln!(out, "_None._\n");
    } else {
        table(
            out,
            &["Lines", "Vis", "Kind", "Name", "Signature"],
            &[Align::L, Align::L, Align::L, Align::L, Align::L],
            &restricted
                .iter()
                .map(|e| {
                    vec![
                        range(e),
                        e.vis.display().to_owned(),
                        e.kind.as_str().to_owned(),
                        pretty::code(&e.name),
                        if e.sig.is_empty() {
                            "—".into()
                        } else {
                            pretty::code(&pretty::cut(&e.sig, 120))
                        },
                    ]
                })
                .collect(),
        );
    }
}

fn sec_imports(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let mut groups: BTreeMap<String, Vec<(usize, String, String)>> = BTreeMap::new();
    let mut uses = 0usize;
    for e in map.of_kind(Kind::Use) {
        uses += 1;
        for m in &e.members {
            let root = m.name.split("::").next().unwrap_or(&m.name).to_owned();
            groups
                .entry(root)
                .or_default()
                .push((m.line, m.name.clone(), m.ty.clone()));
        }
    }
    for e in map.of_kind(Kind::ExternCrate) {
        groups
            .entry(e.name.clone())
            .or_default()
            .push((e.start, e.name.clone(), String::new()));
    }

    let leaves: usize = groups.values().map(|v| v.len()).sum();
    let _ = writeln!(
        out,
        "{uses} `use` declaration(s) expanding to {leaves} imported path(s), from {} root(s).\n",
        groups.len()
    );

    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|(root, items)| {
            let kind = import_kind(root);
            let mut lines: Vec<usize> = items.iter().map(|i| i.0).collect();
            lines.sort_unstable();
            vec![
                pretty::code(root),
                kind.to_owned(),
                items.len().to_string(),
                format!(
                    "{}–{}",
                    lines.first().copied().unwrap_or(0),
                    lines.last().copied().unwrap_or(0)
                ),
            ]
        })
        .collect();
    table(
        out,
        &["Root", "Kind", "Paths", "Lines"],
        &[Align::L, Align::L, Align::R, Align::L],
        &rows,
    );

    let _ = writeln!(out, "<details><summary>Every imported path</summary>\n");
    for (root, items) in &groups {
        let _ = writeln!(out, "**`{root}`** — {}\n", import_kind(root));
        for (line, path, alias) in items {
            if alias.is_empty() {
                let _ = writeln!(out, "- L{line} — `{path}`");
            } else {
                let _ = writeln!(out, "- L{line} — `{path}` ({alias})");
            }
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(out, "</details>\n");
}

fn import_kind(root: &str) -> &'static str {
    match root {
        "std" | "core" | "alloc" | "proc_macro" => "std",
        "crate" | "self" | "super" => "internal",
        _ => "external",
    }
}

fn sec_audit(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let fns: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_fn()).collect();

    let unsafe_fns: Vec<&&Entry> = all.iter().filter(|e| e.attrs.is_unsafe).collect();
    let mut unsafe_blocks: Vec<(usize, usize, String)> = Vec::new();
    for e in &fns {
        for site in &e.metrics.unsafe_sites {
            unsafe_blocks.push((site.start, site.end, e.path.clone()));
        }
    }
    let _ = writeln!(
        out,
        "{} `unsafe` item(s) and {} `unsafe` block(s). Every one of them is a promise the compiler\n\
         is not checking.\n",
        unsafe_fns.len(),
        unsafe_blocks.len()
    );
    if !unsafe_fns.is_empty() {
        table(
            out,
            &["Lines", "Kind", "Name", "Parent"],
            &[Align::L, Align::L, Align::L, Align::L],
            &unsafe_fns
                .iter()
                .map(|e| {
                    vec![
                        range(e),
                        e.kind.as_str().to_owned(),
                        pretty::code(&e.name),
                        parent_label(e),
                    ]
                })
                .collect(),
        );
    }
    if !unsafe_blocks.is_empty() {
        let _ = writeln!(out, "<details><summary>Unsafe blocks</summary>\n");
        let _ = writeln!(out, "| Lines | In |");
        let _ = writeln!(out, "|---|---|");
        for (start, end, owner) in &unsafe_blocks {
            let _ = writeln!(out, "| {start}–{end} | {} |", pretty::code(owner));
        }
        let _ = writeln!(out, "\n</details>\n");
    }

    let mut panics: Vec<(usize, String, String, bool)> = Vec::new();
    for e in &fns {
        for site in &e.metrics.panic_sites {
            panics.push((site.start, site.label.clone(), e.path.clone(), e.is_test()));
        }
    }
    let in_tests = panics.iter().filter(|(_, _, _, test)| *test).count();
    let todos: Vec<&(usize, String, String, bool)> = panics
        .iter()
        .filter(|(_, label, _, _)| label.starts_with("todo") || label.starts_with("unimplemented"))
        .collect();
    let _ = writeln!(
        out,
        "{} panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —\n\
         of which {} are `todo!`/`unimplemented!`. {} are inside tests, {} in production code.\n",
        panics.len(),
        todos.len(),
        in_tests,
        panics.len() - in_tests
    );
    if !panics.is_empty() {
        let shown = limited(&panics, ctx.opts.max_rows);
        table(
            out,
            &["Line", "Macro", "Scope", "In"],
            &[Align::L, Align::L, Align::L, Align::L],
            &shown
                .iter()
                .map(|(line, label, owner, test)| {
                    vec![
                        line.to_string(),
                        pretty::code(label),
                        if *test { "test" } else { "production" }.to_owned(),
                        pretty::code(owner),
                    ]
                })
                .collect(),
        );
        truncated(out, shown.len(), panics.len());
    }

    let deprecated: Vec<&&Entry> = all.iter().filter(|e| e.attrs.deprecated).collect();
    if !deprecated.is_empty() {
        let _ = writeln!(out, "**`#[deprecated]`**\n");
        table(
            out,
            &["Lines", "Kind", "Name"],
            &[Align::L, Align::L, Align::L],
            &deprecated
                .iter()
                .map(|e| vec![range(e), e.kind.as_str().to_owned(), pretty::code(&e.name)])
                .collect(),
        );
    }
}

fn sec_budget(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let layout = &map.layout;
    let rows: Vec<Vec<String>> = vec![
        vec![
            "Blank".into(),
            layout.blank.to_string(),
            pct(layout.blank, map.lines),
        ],
        vec![
            "Comment".into(),
            layout.comment.to_string(),
            pct(layout.comment, map.lines),
        ],
        vec![
            "Code".into(),
            layout.code.to_string(),
            pct(layout.code, map.lines),
        ],
        vec!["Total".into(), map.lines.to_string(), "100%".into()],
    ];
    table(
        out,
        &["Line kind", "Lines", "Share"],
        &[Align::L, Align::R, Align::R],
        &rows,
    );

    let covered: usize = map.roots.iter().map(|e| e.lines()).sum();
    let _ = writeln!(
        out,
        "- Inside a top-level item (attributes and doc comments included): **{covered}** ({})\n\
         - Outside every top-level item: **{}** — {} blank, {} comment, {} code\n",
        pct(covered, map.lines),
        layout.outside,
        layout.outside_blank,
        layout.outside_comment,
        layout.outside_code
    );
    if layout.outside_code > 0 {
        let _ = writeln!(
            out,
            "{} line(s) of code belong to no top-level item. In a file that parsed cleanly that\n\
             should be zero; anything else is text the grammar did not attribute.\n",
            layout.outside_code
        );
    }

    let leading: Vec<&crate::model::Stray> =
        layout.stray.iter().filter(|s| s.leads.is_some()).collect();
    let free: Vec<&crate::model::Stray> =
        layout.stray.iter().filter(|s| s.leads.is_none()).collect();

    if !leading.is_empty() {
        let _ = writeln!(
            out,
            "**`//` comments directly above an item** — {} block(s). Only `///` becomes a doc\n\
             attribute, so the AST does not see these and a tool that moves the item will leave them\n\
             behind. They are the item's de-facto doc comment.\n",
            leading.len()
        );
        let shown = limited(&leading, ctx.opts.max_rows);
        let _ = writeln!(out, "| Lines | Above | Comment |");
        let _ = writeln!(out, "|---|---|---|");
        for stray in shown {
            let _ = writeln!(
                out,
                "| {}–{} | {} | {} |",
                stray.start,
                stray.end,
                pretty::code(stray.leads.as_deref().unwrap_or("")),
                cell(&stray.text)
            );
        }
        let _ = writeln!(out);
        truncated(out, shown.len(), leading.len());
    }

    if !free.is_empty() {
        let _ = writeln!(
            out,
            "**`//` comments that belong to no item** — {} block(s), the file's own section dividers\n\
             and free-floating notes. They are the author's map; comparing them with the one above is\n\
             often the fastest way to find a section that has outgrown its comment.\n",
            free.len()
        );
        let shown = limited(&free, ctx.opts.max_rows);
        let _ = writeln!(out, "| Lines | Comment |");
        let _ = writeln!(out, "|---|---|");
        for stray in shown {
            let _ = writeln!(
                out,
                "| {}–{} | {} |",
                stray.start,
                stray.end,
                cell(&stray.text)
            );
        }
        let _ = writeln!(out);
        truncated(out, shown.len(), free.len());
    }
}

fn sec_recs(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let all = map.all();
    let t = &ctx.opts.thresholds;
    let mut recs: Vec<(u32, String)> = Vec::new();
    let mut push = |weight: u32, text: String| recs.push((weight, text));

    if map.lines >= t.big_file {
        push(
            90,
            format!(
                "**The file is too big to navigate.** {} lines, {} top-level items, {} items in total. \
                 Every edit pays the cost of reading around it. The clusters and prefix regions below \
                 say where the seams are.",
                map.lines,
                map.roots.len(),
                all.len()
            ),
        );
    }

    let mut impls: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_impl()).collect();
    impls.sort_by_key(|e| std::cmp::Reverse(e.children.len()));
    for (rank, e) in impls.iter().enumerate() {
        let methods = e.children.iter().filter(|c| c.kind.is_fn()).count();
        if methods >= t.big_impl_methods || e.lines() >= t.big_impl_lines {
            let verdict = if rank == 0 {
                "This single block is the largest thing in the file; splitting it is the whole refactor."
            } else {
                "A second, independent extraction target."
            };
            push(
                95 - rank as u32,
                format!(
                    "**Extract from {}.** {methods} methods over {} lines ({} of the file) at {}–{}. {verdict}",
                    pretty::code(&e.name),
                    e.lines(),
                    pct(e.lines(), map.lines),
                    e.start,
                    e.end
                ),
            );
        }
    }

    let mut fns: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_fn()).collect();
    fns.sort_by_key(|e| std::cmp::Reverse(e.lines()));
    for e in fns.iter().take(5).filter(|e| e.lines() >= t.big_fn) {
        push(
            70,
            format!(
                "**{} is {} lines** ({}–{}) with {} branches. Long and branchy: the body is doing \
                 several jobs at once.",
                pretty::code(&e.path),
                e.lines(),
                e.start,
                e.end,
                e.metrics.branches()
            ),
        );
    }

    let mut deep: Vec<&Entry> = fns
        .iter()
        .copied()
        .filter(|e| e.metrics.max_depth >= t.deep_fn)
        .collect();
    deep.sort_by_key(|e| std::cmp::Reverse(e.metrics.max_depth));
    for e in deep.iter().take(3) {
        push(
            55,
            format!(
                "**{} nests {} deep** ({}–{}). Past three levels the reader has to hold the \
                 surrounding conditions in their head to read one line.",
                pretty::code(&e.path),
                e.metrics.max_depth,
                e.start,
                e.end
            ),
        );
    }

    let mut branchy: Vec<&Entry> = fns
        .iter()
        .copied()
        .filter(|e| e.metrics.branches() >= t.branchy_fn)
        .collect();
    branchy.sort_by_key(|e| std::cmp::Reverse(e.metrics.branches()));
    for e in branchy.iter().take(3) {
        push(
            55,
            format!(
                "**{} has {} branches** ({}–{}). The number of paths through it is what a test has \
                 to cover.",
                pretty::code(&e.path),
                e.metrics.branches(),
                e.start,
                e.end
            ),
        );
    }

    let undocumented: Vec<&&Entry> = all
        .iter()
        .filter(|e| is_docable(e) && e.vis.is_exported() && !e.attrs.documented())
        .collect();
    if !undocumented.is_empty() {
        push(
            60,
            format!(
                "**{} non-private item(s) have no doc comment** — the surface the rest of the crate \
                 depends on is the part that most needs one. See [Documentation coverage]({})",
                undocumented.len(),
                ctx.link("docs")
            ),
        );
    }

    let docable = all.iter().filter(|e| is_docable(e)).count();
    let documented = all
        .iter()
        .filter(|e| is_docable(e) && e.attrs.documented())
        .count();
    if docable > 20 && documented * 2 < docable {
        push(
            40,
            format!(
                "**Fewer than half of the documentable items are documented** ({} / {}). In a file \
                 this size the doc comment is the only thing that survives a move.",
                documented, docable
            ),
        );
    }

    let tests: Vec<&Entry> = test_items(&all);
    let test_lines: usize = tests.iter().map(|e| e.lines()).sum();
    if tests.is_empty() {
        push(
            65,
            "**Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module."
                .into(),
        );
    } else if test_lines * 2 > map.lines {
        push(
            50,
            format!(
                "**The tests are more than half the file** ({} of {} lines, {} test items). Move them \
                 to a sibling `tests` module file so the production code can be read on its own.",
                test_lines,
                map.lines,
                tests.len()
            ),
        );
    } else {
        push(
            35,
            format!(
                "**{} test item(s) cover {} lines** ({}) against {} functions. Check the branchy \
                 functions above are the ones covered.",
                tests.len(),
                test_lines,
                pct(test_lines, map.lines),
                fns.len()
            ),
        );
    }

    if ctx.opts.graph {
        let graph = Graph::build(&all);
        let hubs = graph.hubs(t.hub_callers);
        if let Some(&top) = hubs.first() {
            push(
                60,
                format!(
                    "**{} is called from {} places in this file.** It is an interface whether or not \
                     it looks like one — changing its signature touches all of them.",
                    pretty::code(&graph.nodes[top].name),
                    graph.in_degree(top)
                ),
            );
        }
        let collisions = graph.collisions();
        let ambiguous: Vec<&(&str, &[usize])> = collisions
            .iter()
            .filter(|(name, _)| !graph.is_cfg_pair(name))
            .collect();
        if !ambiguous.is_empty() {
            push(
                45,
                format!(
                    "**{} name(s) are defined more than once in this file.** Every call-graph edge to \
                     them is ambiguous; they are also the first thing a reader stumbles on when \
                     searching for a name.",
                    ambiguous.len()
                ),
            );
        }
        let isolated: Vec<usize> = graph
            .isolated()
            .into_iter()
            .filter(|&i| !graph.nodes[i].vis.is_exported())
            .collect();
        if !isolated.is_empty() {
            push(
                40,
                format!(
                    "**{} private item(s) are referenced nowhere in this file** — dead code, or \
                     reached from another module. Worth a look either way.",
                    isolated.len()
                ),
            );
        }
    }

    let unsafe_blocks: usize = fns.iter().map(|e| e.metrics.unsafe_sites.len()).sum();
    let unsafe_fns = all.iter().filter(|e| e.attrs.is_unsafe).count();
    if unsafe_blocks > 0 || unsafe_fns > 0 {
        push(
            50,
            format!(
                "**{unsafe_fns} `unsafe` item(s), {unsafe_blocks} `unsafe` block(s).** Each one is an \
                 invariant the compiler cannot check; see [Unsafe, panics and unwraps]({})",
                ctx.link("audit")
            ),
        );
    }

    let panic_sites: usize = fns.iter().map(|e| e.metrics.panic_sites.len()).sum();
    let todo_sites: usize = fns
        .iter()
        .flat_map(|e| e.metrics.panic_sites.iter())
        .filter(|s| s.label.starts_with("todo") || s.label.starts_with("unimplemented"))
        .count();
    if todo_sites > 0 {
        push(
            55,
            format!(
                "**{todo_sites} `todo!`/`unimplemented!` site(s)** — unfinished paths that panic at \
                 runtime."
            ),
        );
    } else if panic_sites > 0 {
        push(
            25,
            format!(
                "**{panic_sites} panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`)."
            ),
        );
    }

    let unwraps: usize = fns.iter().map(|e| e.metrics.unwraps).sum();
    if unwraps > 0 {
        push(
            30,
            format!("**{unwraps} `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried."),
        );
    }

    if recs.is_empty() {
        let _ = writeln!(
            out,
            "_Nothing crosses any threshold. Thresholds: file ≥ {} lines, impl ≥ {} methods or ≥ {} \
             lines, function ≥ {} lines, nesting ≥ {}, branches ≥ {}, hub ≥ {} callers, cluster ≥ {} \
             items._\n",
            t.big_file, t.big_impl_methods, t.big_impl_lines, t.big_fn, t.deep_fn, t.branchy_fn,
            t.hub_callers, t.cluster
        );
        return;
    }

    // Stable descending by weight: equal-weight recommendations keep the order they were
    // pushed in, which is the order the rules are written in.
    recs.sort_by_key(|rec| std::cmp::Reverse(rec.0));
    let _ = writeln!(
        out,
        "Ranked by how much of the file the problem covers, not by how easy it is to fix. \
         Thresholds: file ≥ {} lines, impl ≥ {} methods or ≥ {} lines, function ≥ {} lines, nesting \
         ≥ {}, branches ≥ {}, hub ≥ {} callers, cluster ≥ {} items.\n",
        t.big_file, t.big_impl_methods, t.big_impl_lines, t.big_fn, t.deep_fn, t.branchy_fn,
        t.hub_callers, t.cluster
    );
    for (index, (_, text)) in recs.iter().enumerate() {
        let _ = writeln!(out, "{}. {text}\n", index + 1);
    }
}

fn sec_index(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let mut all = map.all();
    all.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.start.cmp(&b.start)));
    let _ = writeln!(out, "Every item, alphabetically. {} rows.\n", all.len());
    let _ = writeln!(out, "<details><summary>Show</summary>\n");
    let _ = writeln!(out, "| Name | Kind | Lines | Len | Vis | Parent |");
    let _ = writeln!(out, "|---|---|---|---:|---|---|");
    for e in &all {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            pretty::code(&pretty::cut(&e.name, 60)),
            e.kind.as_str(),
            range(e),
            e.lines(),
            e.vis.display(),
            parent_label(e)
        );
    }
    let _ = writeln!(out, "\n</details>\n");
}

fn sec_doccorpus(out: &mut String, ctx: &Ctx) {
    let map = ctx.map;
    let mut documented: Vec<&Entry> = map
        .all()
        .into_iter()
        .filter(|e| is_docable(e) && e.attrs.documented())
        .collect();
    documented.sort_by_key(|e| e.start);
    let cap = ctx.opts.max_rows.max(200);
    let shown = limited(&documented, cap);
    let _ = writeln!(
        out,
        "The doc comments verbatim, in file order — the `why` that a move would otherwise lose.\n\
         {} of {} documented items shown.\n",
        shown.len(),
        documented.len()
    );
    for e in shown {
        let _ = writeln!(
            out,
            "#### {} — lines {}–{}\n",
            pretty::code(&e.path),
            e.start,
            e.end
        );
        if let Some(doc) = e.attrs.full() {
            for line in doc.lines() {
                if line.trim().is_empty() {
                    let _ = writeln!(out, ">");
                } else {
                    let _ = writeln!(out, "> {}", cell(line.trim_end()));
                }
            }
            let _ = writeln!(out);
        }
    }
    if shown.len() < documented.len() {
        let _ = writeln!(
            out,
            "_{} more documented item(s) not shown — raise `--max-rows`._\n",
            documented.len() - shown.len()
        );
    }
}

fn sec_regen(out: &mut String, ctx: &Ctx) {
    let _ = writeln!(
        out,
        "```sh\n# from the repository root\n{}\n```\n",
        ctx.argv
    );
    let _ = writeln!(
        out,
        "The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,\n\
         and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.\n"
    );
    let _ = writeln!(out, "```sh");
    let _ = writeln!(
        out,
        "cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \\"
    );
    let _ = writeln!(
        out,
        "    {} -o {}.map.md",
        pretty::code(&ctx.map.path),
        pretty::code(&ctx.map.path)
    );
    let _ = writeln!(out, "```\n");
    let _ = writeln!(
        out,
        "Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the\n\
         doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the\n\
         heading, and several files at once for an aggregate view.\n"
    );
}

// ------------------------------------------------------------------ helpers

#[derive(Clone, Copy)]
enum Align {
    L,
    R,
}

// `&Vec<Vec<String>>` rather than `&[Vec<String>]` on purpose: it lets every caller pass
// a freshly built `&rows.iter().map(..).collect()` without a turbofish, because the
// element type is then known from the parameter. Taking a slice instead makes the
// `collect()` target unconstrained and every one of those call sites a type error.
#[allow(clippy::ptr_arg)]
fn table(out: &mut String, headers: &[&str], aligns: &[Align], rows: &Vec<Vec<String>>) {
    if rows.is_empty() {
        let _ = writeln!(out, "_None._\n");
        return;
    }
    let mut head = String::from("|");
    for header in headers {
        let _ = write!(head, " {header} |");
    }
    let _ = writeln!(out, "{head}");
    let mut sep = String::from("|");
    for align in aligns {
        sep.push_str(match align {
            Align::L => " --- |",
            Align::R => " ---: |",
        });
    }
    let _ = writeln!(out, "{sep}");
    for row in rows {
        let mut line = String::from("|");
        for value in row {
            let _ = write!(line, " {value} |");
        }
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out);
}

fn kv(key: &str, value: impl Into<String>) -> Vec<String> {
    vec![cell(key), cell(&value.into())]
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|")
        .replace(['\n', '\r'], " ")
        .trim()
        .to_owned()
}

fn range(e: &Entry) -> String {
    format!("{}–{}", e.start, e.end)
}

fn pct(part: usize, whole: usize) -> String {
    if whole == 0 {
        "—".into()
    } else {
        format!("{:.1}%", 100.0 * part as f64 / whole as f64)
    }
}

fn limited<T>(items: &[T], max: usize) -> &[T] {
    if max == 0 || items.len() <= max {
        items
    } else {
        &items[..max]
    }
}

fn truncated(out: &mut String, shown: usize, total: usize) {
    if shown < total {
        let _ = writeln!(
            out,
            "_Showing {shown} of {total} — raise `--max-rows` for the rest._\n"
        );
    }
}

fn parent_label(e: &Entry) -> String {
    match e.parent() {
        "" => "—".to_owned(),
        parent => pretty::code(parent),
    }
}

/// The notes column: test/unsafe/cfg markers plus the doc summary.
fn notes(e: &Entry) -> String {
    let mut parts: Vec<String> = Vec::new();
    if e.attrs.test {
        parts.push("test".into());
    }
    if e.attrs.ignore {
        parts.push("`#[ignore]`".into());
    }
    if e.attrs.is_async {
        parts.push("async".into());
    }
    if e.attrs.is_unsafe {
        parts.push("unsafe".into());
    }
    if e.attrs.inline {
        parts.push("inline".into());
    }
    if e.attrs.deprecated {
        parts.push("deprecated".into());
    }
    if e.is_nested {
        parts.push("nested".into());
    }
    if !e.metrics.unsafe_sites.is_empty() {
        parts.push(format!("{} unsafe blk", e.metrics.unsafe_sites.len()));
    }
    if e.metrics.awaits > 0 {
        parts.push(format!("{} await", e.metrics.awaits));
    }
    for cfg in &e.attrs.cfg {
        parts.push(cfg.clone());
    }
    if let Some(doc) = e.attrs.summary(110) {
        parts.push(doc);
    }
    if parts.is_empty() {
        "—".into()
    } else {
        cell(&pretty::cut(&parts.join(" · "), 150))
    }
}

fn is_docable(e: &Entry) -> bool {
    !matches!(e.kind, Kind::Use | Kind::ModuleAttr | Kind::Verbatim)
}

/// Test items: everything marked `#[test]` / `#[cfg(test)]` that is not itself a module.
/// Used everywhere a test count appears, so the counts cannot disagree.
fn test_items<'a>(all: &[&'a Entry]) -> Vec<&'a Entry> {
    all.iter()
        .copied()
        .filter(|e| e.is_test() && e.kind != Kind::Mod)
        .collect()
}

fn test_modules<'a>(all: &[&'a Entry]) -> Vec<&'a Entry> {
    all.iter()
        .copied()
        .filter(|e| e.kind == Kind::Mod && e.attrs.test)
        .collect()
}
