//! The data model: what the parser produces, what the analyses consume, what the
//! renderer prints. Nothing here touches `syn`, so the shape of the map is decided
//! in one place.

/// What an item is. One variant per thing the renderer treats differently.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Kind {
    /// An inner attribute of the file (`#![...]`, including `//!` docs).
    ModuleAttr,
    Use,
    Mod,
    ExternCrate,
    ExternBlock,
    Struct,
    Enum,
    Union,
    Trait,
    TraitAlias,
    TypeAlias,
    Const,
    Static,
    Fn,
    Macro,
    Impl,
    TraitImpl,
    Method,
    AssocConst,
    AssocType,
    Verbatim,
}

impl Kind {
    /// Every kind, in the order the summary table uses.
    pub const ALL: &'static [Kind] = &[
        Kind::Fn,
        Kind::Method,
        Kind::Struct,
        Kind::Enum,
        Kind::Union,
        Kind::Trait,
        Kind::TraitAlias,
        Kind::TypeAlias,
        Kind::Impl,
        Kind::TraitImpl,
        Kind::Const,
        Kind::Static,
        Kind::AssocConst,
        Kind::AssocType,
        Kind::Mod,
        Kind::Use,
        Kind::ExternCrate,
        Kind::ExternBlock,
        Kind::Macro,
        Kind::ModuleAttr,
        Kind::Verbatim,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::ModuleAttr => "module attr",
            Kind::Use => "use",
            Kind::Mod => "mod",
            Kind::ExternCrate => "extern crate",
            Kind::ExternBlock => "extern block",
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Union => "union",
            Kind::Trait => "trait",
            Kind::TraitAlias => "trait alias",
            Kind::TypeAlias => "type alias",
            Kind::Const => "const",
            Kind::Static => "static",
            Kind::Fn => "fn",
            Kind::Macro => "macro",
            Kind::Impl => "impl",
            Kind::TraitImpl => "trait impl",
            Kind::Method => "method",
            Kind::AssocConst => "assoc const",
            Kind::AssocType => "assoc type",
            Kind::Verbatim => "unparsed",
        }
    }

    pub fn is_fn(self) -> bool {
        matches!(self, Kind::Fn | Kind::Method)
    }

    pub fn is_impl(self) -> bool {
        matches!(self, Kind::Impl | Kind::TraitImpl)
    }

    pub fn is_type(self) -> bool {
        matches!(
            self,
            Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::TraitAlias
        )
    }

    pub fn is_value(self) -> bool {
        matches!(self, Kind::Const | Kind::Static | Kind::AssocConst)
    }
}

/// Visibility, kept as its own type so `pub` and `pub(crate)` never get mixed up.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Vis {
    Private,
    Pub,
    PubCrate,
    PubSuper,
    /// Anything else, already rendered: `pub(in crate::x)`.
    PubIn(String),
}

impl Vis {
    /// The keyword form, or `""` for private.
    pub fn as_str(&self) -> &str {
        match self {
            Vis::Private => "",
            Vis::Pub => "pub",
            Vis::PubCrate => "pub(crate)",
            Vis::PubSuper => "pub(super)",
            Vis::PubIn(s) => s,
        }
    }

    /// Reachable from outside the crate — the crate's real API surface.
    pub fn is_public(&self) -> bool {
        matches!(self, Vis::Pub)
    }

    /// `pub(crate)` / `pub(super)` / `pub(in ...)` — reachable outside the module.
    pub fn is_restricted(&self) -> bool {
        matches!(self, Vis::PubCrate | Vis::PubSuper | Vis::PubIn(_))
    }

    /// Anything that is not plain private.
    pub fn is_exported(&self) -> bool {
        !matches!(self, Vis::Private)
    }

    /// How a table prints it (`—` when private).
    pub fn display(&self) -> &str {
        match self {
            Vis::Private => "—",
            other => other.as_str(),
        }
    }
}

/// The receiver of a method: `&self` vs `&mut self` vs `self` vs none.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Recv {
    /// Not a method (associated function, free function, non-fn item).
    #[default]
    None,
    Ref,
    RefMut,
    Value,
}

impl Recv {
    pub fn as_str(self) -> &'static str {
        match self {
            Recv::None => "",
            Recv::Ref => "&self",
            Recv::RefMut => "&mut self",
            Recv::Value => "self",
        }
    }

    pub fn display(self) -> &'static str {
        match self {
            Recv::None => "—",
            other => other.as_str(),
        }
    }
}

/// A line range of something interesting inside a body.
#[derive(Clone, Debug)]
pub struct Site {
    pub start: usize,
    pub end: usize,
    /// A short label (`unsafe`, `todo!`, `panic!`, …).
    pub label: String,
}

/// Numbers measured over one function body. Every field is a count of syntactic
/// nodes, not a claim about runtime behaviour.
#[derive(Clone, Debug, Default)]
pub struct Metrics {
    /// Statements directly in the body block.
    pub stmts: usize,
    /// `let` bindings anywhere in the body (including nested blocks).
    pub lets: usize,
    /// Deepest nesting of block-introducing expressions (`if`/`match`/loop/closure/…).
    pub max_depth: usize,
    pub ifs: usize,
    pub matches: usize,
    pub match_arms: usize,
    pub loops: usize,
    pub closures: usize,
    pub awaits: usize,
    pub returns: usize,
    /// `.unwrap()` / `.expect(..)` calls.
    pub unwraps: usize,
    /// `self.field` reads (a read that is the target of an assignment is counted
    /// in `self_writes` instead).
    pub self_reads: usize,
    /// `self.field = ..` / `self.field += ..`.
    pub self_writes: usize,
    pub unsafe_sites: Vec<Site>,
    pub panic_sites: Vec<Site>,
    /// `self.foo(..)` — a call that can only be a method of this type.
    pub calls_self: Vec<String>,
    /// `Self::foo` — an associated function of the **same type**, so it may only land on an
    /// item with the same owner. This is what keeps four different `new` constructors from
    /// each claiming every `Self::new(..)` in the file.
    pub calls_self_ty: Vec<String>,
    /// `foo(..)`, `crate::foo`, `super::foo` — a call that names a free function.
    pub calls_bare: Vec<String>,
    /// `x.foo(..)` on a receiver that is not `self`. A real call, but which type it lands
    /// on cannot be known without resolving types, so these do **not** become call-graph
    /// edges — that is what keeps `x.len()` from being attributed to a `len` defined here.
    pub calls_other: Vec<String>,
    /// Union of the four, deduped and sorted. For display and for "does this body call
    /// anything at all".
    pub calls: Vec<String>,
}

impl Metrics {
    /// Branch count: the crude cyclomatic numerator.
    pub fn branches(&self) -> usize {
        self.ifs + self.match_arms + self.loops
    }

    /// `1 + branches` — McCabe's number without short-circuit operators.
    pub fn complexity(&self) -> usize {
        1 + self.branches()
    }

    pub fn is_measured(&self) -> bool {
        self.stmts > 0
            || self.max_depth > 0
            || !self.calls.is_empty()
            || !self.unsafe_sites.is_empty()
            || !self.panic_sites.is_empty()
    }
}

/// A field of a struct/union, or a variant of an enum.
#[derive(Clone, Debug)]
pub struct Member {
    /// `field` or `variant`.
    pub kind: &'static str,
    pub name: String,
    pub ty: String,
    pub line: usize,
    pub vis: Vis,
    pub doc: Option<String>,
}

/// Attributes worth knowing about, pre-digested.
#[derive(Clone, Debug, Default)]
pub struct Attrs {
    /// Doc-comment lines, verbatim, in order.
    pub doc: Vec<String>,
    /// `cfg(..)` predicates as written.
    pub cfg: Vec<String>,
    /// `derive(..)` entries.
    pub derives: Vec<String>,
    pub test: bool,
    pub ignore: bool,
    pub is_unsafe: bool,
    pub is_async: bool,
    pub inline: bool,
    pub deprecated: bool,
    pub repr: Vec<String>,
}

impl Attrs {
    pub fn documented(&self) -> bool {
        !self.doc.is_empty()
    }

    pub fn doc_lines(&self) -> usize {
        self.doc.len()
    }

    /// First non-empty doc line, flattened and cut to `max` characters.
    pub fn summary(&self, max: usize) -> Option<String> {
        let first = self.doc.iter().find(|l| !l.trim().is_empty())?;
        let flat = first.split_whitespace().collect::<Vec<_>>().join(" ");
        Some(crate::pretty::cut(&flat, max))
    }

    /// The whole doc block, one line per entry.
    pub fn full(&self) -> Option<String> {
        if self.doc.is_empty() {
            None
        } else {
            Some(self.doc.join("\n"))
        }
    }
}

/// One item: a node of the map.
#[derive(Clone, Debug)]
pub struct Entry {
    pub kind: Kind,
    /// The bare name (`render`, `WorkspaceWindow`, `crate::foo` for a `use`).
    pub name: String,
    /// `parent::name`, so a name is unique enough to search for.
    pub path: String,
    pub vis: Vis,
    /// 1-based first line of the item, attributes and doc comments included.
    pub start: usize,
    /// 1-based last line of the item.
    pub end: usize,
    pub attrs: Attrs,
    /// Rendered signature (`pub fn render(&mut self, cx: &mut Context<Self>) -> AnyElement`).
    pub sig: String,
    pub recv: Recv,
    pub metrics: Metrics,
    /// Struct/union fields, enum variants.
    pub members: Vec<Member>,
    pub children: Vec<Entry>,
    /// Item nesting: 0 for a top-level item.
    pub depth: usize,
    /// True when the item is declared inside a function body.
    pub is_nested: bool,
}

impl Entry {
    /// Lines spanned, doc comments included.
    pub fn lines(&self) -> usize {
        self.end.saturating_sub(self.start) + 1
    }

    pub fn is_test(&self) -> bool {
        self.attrs.test
    }

    /// The owning item's label, derived from `path`. `impl Foo::bar` → `impl Foo`;
    /// `tests::helper` → `tests`; a free function has no parent.
    pub fn parent(&self) -> &str {
        match self.path.rfind("::") {
            Some(at) => &self.path[..at],
            None => "",
        }
    }

    /// Self and all descendants, parents first.
    pub fn walk<'a>(&'a self, out: &mut Vec<&'a Entry>) {
        out.push(self);
        for c in &self.children {
            c.walk(out);
        }
    }
}

/// A run of `//` comment lines that no item covers.
#[derive(Clone, Debug)]
pub struct Stray {
    pub start: usize,
    pub end: usize,
    /// First line of the run, flattened and cut.
    pub text: String,
    /// The item the run sits directly above, if any. A `//` block on the line immediately
    /// before an item is that item's de-facto doc comment — the AST does not see it,
    /// because only `///` becomes an attribute.
    pub leads: Option<String>,
}

/// How the file's lines are spent, and the comments that belong to no item.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub blank: usize,
    pub comment: usize,
    pub code: usize,
    /// Lines not inside any top-level item.
    pub outside: usize,
    pub outside_blank: usize,
    pub outside_comment: usize,
    pub outside_code: usize,
    pub stray: Vec<Stray>,
}

/// One parsed file.
#[derive(Clone, Debug)]
pub struct FileMap {
    /// The path as given on the command line.
    pub path: String,
    pub lines: usize,
    pub bytes: usize,
    pub commit: String,
    pub dirty: bool,
    pub layout: Layout,
    /// Top-level items in file order (inner attributes first).
    pub roots: Vec<Entry>,
}

impl FileMap {
    /// Every item, parents before children.
    pub fn all(&self) -> Vec<&Entry> {
        let mut out = Vec::new();
        for r in &self.roots {
            r.walk(&mut out);
        }
        out
    }

    /// Every item of a kind.
    pub fn of_kind(&self, kind: Kind) -> Vec<&Entry> {
        self.all().into_iter().filter(|e| e.kind == kind).collect()
    }

    pub fn count(&self, kind: Kind) -> usize {
        self.all().iter().filter(|e| e.kind == kind).count()
    }
}
