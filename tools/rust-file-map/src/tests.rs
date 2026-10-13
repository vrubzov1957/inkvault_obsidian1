//! Tests for the map itself.
//!
//! The subject is the *analysis*, so the fixtures are small sources written to contain
//! one of everything the tool claims to handle. Each test asserts a property the tool
//! promises, and each one fails if the corresponding analysis silently stops working.

use std::collections::BTreeSet;

use crate::graph::Graph;
use crate::model::Kind;
use crate::parse;
use crate::pretty;
use crate::render;

/// A source that exercises every construct the map has a section for.
const SAMPLE: &str = r#"
//! Module docs.

use std::collections::HashMap;
use crate::core::{Alpha, Beta as Gamma, *};
use gpui::{App, Window};

/// The limit.
pub const LIMIT: usize = 4;

/// A thing.
#[derive(Clone, Debug)]
pub struct Widget {
    /// How wide.
    pub width: f32,
    height: f32,
    hidden: bool,
}

/// What it can be.
pub enum Mode {
    Idle,
    Busy(u32),
    Failed { reason: String },
}

/// Something that renders.
pub trait Render {
    /// Render it.
    fn render(&self) -> String;
    fn size(&self) -> usize {
        0
    }
}

impl Widget {
    /// Make one.
    pub fn new(width: f32) -> Self {
        Self { width, height: 0.0, hidden: false }
    }

    pub fn render(&self) -> String {
        let text = self.label();
        // A comment directly above the next item.
        self.poke();
        let _ = text.len();
        let _ = unsafe { std::ptr::read(&self.width) };
        todo!("later");
        text
    }

    fn label(&self) -> String {
        String::from("x")
    }

    fn poke(&mut self) {
        self.hidden = true;
    }

    fn clone_it(&self) -> Widget {
        Self::new(1.0)
    }
}

impl Render for Widget {
    fn render(&self) -> String {
        self.label()
    }
}

pub struct Gadget;

impl Gadget {
    pub fn new() -> Self {
        Gadget
    }

    fn fresh(&self) -> Gadget {
        Self::new()
    }
}

#[cfg(target_os = "windows")]
fn caption() -> u32 {
    1
}

#[cfg(not(target_os = "windows"))]
fn caption() -> u32 {
    2
}

fn len() -> usize {
    0
}

fn helper() -> usize {
    fn nested() -> usize {
        1
    }
    let widget = Widget::new(1.0);
    let values: Vec<usize> = Vec::new();
    let _ = values.len();
    let _ = widget.render();
    nested()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(helper(), 1);
    }

    #[test]
    #[ignore]
    fn slow() {}
}
"#;

fn map() -> crate::model::FileMap {
    parse::build("sample.rs", SAMPLE).expect("the sample parses")
}

fn render_with(opts: &render::Options) -> String {
    render::render(&[map()], opts, "rust-file-map sample.rs", "Sample file map")
}

fn anchors(doc: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut cursor = 0;
    while let Some(at) = doc[cursor..].find("<a id=\"") {
        let start = cursor + at + "<a id=\"".len();
        let end = start + doc[start..].find('"').expect("an anchor closes its id");
        out.insert(doc[start..end].to_owned());
        cursor = end;
    }
    out
}

fn links(doc: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut cursor = 0;
    while let Some(at) = doc[cursor..].find("](#") {
        let start = cursor + at + "](#".len();
        let end = start + doc[start..].find(')').expect("a link closes its target");
        out.insert(doc[start..end].to_owned());
        cursor = end;
    }
    out
}

/// Every `](#…)` in the document must resolve to an `<a id="…">` the document emits.
/// The ids are explicit precisely so that this holds for headings containing backticks,
/// en-dashes and parentheses, which a host's own slugger would mangle.
#[test]
fn every_link_resolves_to_an_anchor_that_exists() {
    for opts in [
        render::Options::default(),
        render::Options {
            docs: true,
            ..render::Options::default()
        },
        render::Options {
            graph: false,
            ..render::Options::default()
        },
    ] {
        let doc = render_with(&opts);
        let ids = anchors(&doc);
        let targets = links(&doc);
        let dangling: Vec<&String> = targets.difference(&ids).collect();
        assert!(
            dangling.is_empty(),
            "unresolved links {dangling:?} for options {opts:?}"
        );
        assert!(!targets.is_empty(), "the document links to nothing at all");
    }
}

/// The line-range map is the backbone: it must list every top-level item, in file order,
/// with the same line numbers the parser found.
#[test]
fn the_line_range_map_lists_every_top_level_item() {
    let map = map();
    let doc = render_with(&render::Options::default());
    let marker = doc
        .find("Everything in file order.")
        .expect("the line-range map has an introduction");
    let start = marker + doc[marker..].find("```text\n").expect("a code block") + "```text\n".len();
    let end = start + doc[start..].find("\n```").expect("the block closes");
    let rows: Vec<&str> = doc[start..end].lines().collect();

    assert_eq!(
        rows.len(),
        map.roots.len(),
        "one row per top-level item, no more and no fewer"
    );
    for (row, root) in rows.iter().zip(&map.roots) {
        assert!(
            row.contains(&format!("{}–{}", root.start, root.end)),
            "row {row:?} does not carry the span of {}",
            root.path
        );
    }
}

/// Line numbers are 1-based, ordered, and inside the file.
#[test]
fn every_item_has_a_sane_span() {
    let map = map();
    for entry in map.all() {
        assert!(
            entry.start >= 1 && entry.end <= map.lines,
            "{} has span {}–{} outside 1–{}",
            entry.path,
            entry.start,
            entry.end,
            map.lines
        );
        assert!(
            entry.start <= entry.end,
            "{} has an inverted span {}–{}",
            entry.path,
            entry.start,
            entry.end
        );
    }
}

#[test]
fn items_are_classified_as_the_source_says() {
    let map = map();
    assert_eq!(map.count(Kind::Struct), 2, "Widget and Gadget");
    assert_eq!(map.count(Kind::Enum), 1, "Mode");
    assert_eq!(map.count(Kind::Trait), 1, "Render");
    assert_eq!(map.count(Kind::Impl), 2, "impl Widget and impl Gadget");
    assert_eq!(map.count(Kind::TraitImpl), 1, "Render for Widget");
    assert_eq!(map.count(Kind::Const), 1, "LIMIT");
    // Free functions only: the two `caption`s, `len`, `helper`, the `nested` declared
    // inside `helper`, and the two `#[test]` functions.
    assert_eq!(map.count(Kind::Fn), 7);
    assert_eq!(
        map.count(Kind::Use),
        4,
        "three at the top plus `super::*` in the tests"
    );
    assert_eq!(map.count(Kind::Mod), 1, "the test module");

    let widget = map
        .all()
        .into_iter()
        .find(|e| e.kind == Kind::Struct && e.name == "Widget")
        .expect("Widget is in the map");
    assert_eq!(widget.members.len(), 3, "three fields");
    assert_eq!(widget.vis.as_str(), "pub");
    assert_eq!(widget.attrs.derives, vec!["Clone", "Debug"]);

    let mode = map
        .all()
        .into_iter()
        .find(|e| e.kind == Kind::Enum)
        .expect("Mode is in the map");
    assert_eq!(mode.members.len(), 3, "three variants");
    assert_eq!(mode.members[1].ty, "(u32)");
}

#[test]
fn a_nested_function_is_its_own_item_and_not_folded_into_its_parent() {
    let map = map();
    let nested = map
        .all()
        .into_iter()
        .find(|e| e.name == "nested")
        .expect("the nested function is in the map");
    assert!(nested.is_nested);
    assert_eq!(nested.parent(), "helper");
}

/// `x.len()` on a local cannot be known to call a `len` defined here, so it must not draw
/// an edge. `self.label()` can only be this type's method, so it must.
#[test]
fn the_call_graph_ignores_calls_on_unknown_receivers() {
    let map = map();
    let all = map.all();
    let graph = Graph::build(&all);

    let len_node = *graph
        .by_name
        .get("len")
        .and_then(|nodes| nodes.first())
        .expect("the free `len` is a node");
    assert_eq!(
        graph.in_degree(len_node),
        0,
        "`values.len()` must not be attributed to the `len` in this file"
    );

    let label_node = *graph
        .by_name
        .get("label")
        .and_then(|nodes| nodes.first())
        .expect("the method `label` is a node");
    assert!(
        graph.in_degree(label_node) >= 1,
        "`self.label()` must reach the method `label`"
    );
}

/// `Self::new(..)` belongs to the enclosing type, so two types with a `new` must not
/// each claim the other's call sites.
#[test]
fn self_calls_stay_inside_their_own_type() {
    let map = map();
    let all = map.all();
    let graph = Graph::build(&all);

    let widget_new = *graph
        .by_name
        .get("new")
        .expect("two `new`s")
        .iter()
        .find(|&&i| graph.nodes[i].parent() == "impl Widget")
        .expect("Widget's `new` is a node");
    let callers: Vec<&str> = graph.callers[widget_new]
        .iter()
        .map(|&i| graph.nodes[i].name.as_str())
        .collect();

    assert!(
        callers.contains(&"clone_it"),
        "`Self::new(..)` inside `impl Widget` must reach `impl Widget::new`, got {callers:?}"
    );
    assert!(
        !callers.contains(&"fresh"),
        "`Self::new(..)` inside `impl Gadget` must not reach `impl Widget::new`"
    );
}

/// A `#[cfg]`-gated pair is one function per target, not an ambiguity; a same-name pair
/// without differing `cfg` is a real collision.
#[test]
fn cfg_alternatives_are_not_ambiguities() {
    let map = map();
    let graph = Graph::build(&map.all());
    assert!(graph.is_cfg_pair("caption"), "the cfg pair is recognised");
    assert!(
        !graph.is_cfg_pair("render"),
        "two `render`s without cfg are not"
    );

    let ambiguous: Vec<&str> = graph
        .collisions()
        .into_iter()
        .filter(|(name, _)| !graph.is_cfg_pair(name))
        .map(|(name, _)| name)
        .collect();
    assert!(ambiguous.contains(&"new"), "`new` is genuinely ambiguous");
    assert!(!ambiguous.contains(&"caption"));
}

#[test]
fn body_metrics_are_measured_from_the_body() {
    let map = map();
    let render_fn = map
        .all()
        .into_iter()
        .find(|e| e.name == "render" && e.parent() == "impl Widget")
        .expect("Widget::render is in the map");
    let metrics = &render_fn.metrics;

    assert_eq!(render_fn.recv, crate::model::Recv::Ref, "`&self`");
    assert_eq!(
        metrics.stmts, 6,
        "six statements at the top level of the body"
    );
    // `let` is counted everywhere in the body, not just at the top level: `text`, and the
    // two discarded `let _` bindings.
    assert_eq!(metrics.lets, 3, "three `let` bindings in the body");
    assert_eq!(metrics.unsafe_sites.len(), 1, "one unsafe block");
    assert_eq!(metrics.panic_sites.len(), 1, "one `todo!`");
    assert!(
        metrics.self_writes == 0 && metrics.self_reads == 1,
        "`self.width` is read once and written never, got {} reads / {} writes",
        metrics.self_reads,
        metrics.self_writes
    );
    assert!(metrics.calls_self.contains(&"label".to_owned()));
    assert!(metrics.calls_self.contains(&"poke".to_owned()));
    assert!(
        metrics.calls_other.contains(&"len".to_owned()),
        "`text.len()` is recorded but not resolved"
    );
}

#[test]
fn the_pretty_printer_renders_types_as_written() {
    let file = syn::parse_file("pub fn f(x: Vec<String>) -> HashMap<u32, Vec<u8>> {}").unwrap();
    let item = match &file.items[0] {
        syn::Item::Fn(f) => f,
        other => panic!("expected a function, got {other:?}"),
    };
    let sig = pretty::ts(item);
    assert!(sig.contains("Vec<String>"), "got {sig}");
    assert!(sig.contains("HashMap<u32, Vec<u8>>"), "got {sig}");
    assert!(
        !sig.contains(" < "),
        "no stray spaces around the angle brackets"
    );
}

/// Nothing may leak a hash-map iteration order into the document.
#[test]
fn the_document_is_deterministic() {
    let opts = render::Options {
        docs: true,
        ..render::Options::default()
    };
    let first = render_with(&opts);
    let second = render_with(&opts);
    assert_eq!(first, second, "two runs must produce byte-identical output");
}
