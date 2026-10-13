//! `syn` → [`FileMap`]. The only module that knows the shape of `syn`'s AST.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Attribute, Expr, ExprLit, Field, Fields, File, FnArg, ForeignItem, ImplItem, Item, Lit, Meta,
    Pat, PatType, ReturnType, Signature, Stmt, TraitItem, UseTree, Variant, Visibility,
};

use crate::metrics;
use crate::model::{Attrs, Entry, FileMap, Kind, Layout, Member, Metrics, Recv, Stray, Vis};
use crate::pretty;

/// Parse one file into a map. `commit` / `dirty` are stamped in by the caller.
pub fn build(path: &str, src: &str) -> Result<FileMap, syn::Error> {
    let file: File = syn::parse_file(src)?;
    let mut roots: Vec<Entry> = Vec::new();
    for attr in &file.attrs {
        roots.push(inner_attr(attr));
    }
    for item in &file.items {
        roots.push(item_entry(item, "", 0, false));
    }
    Ok(FileMap {
        path: path.to_owned(),
        lines: src.lines().count(),
        bytes: src.len(),
        commit: String::new(),
        dirty: false,
        layout: layout_of(src, &roots),
        roots,
    })
}

/// Classify every line as blank / comment / code, and collect the `//` comments that
/// sit outside every top-level item.
fn layout_of(src: &str, roots: &[Entry]) -> Layout {
    let lines: Vec<&str> = src.lines().collect();
    let mut covered = vec![false; lines.len() + 2];
    for root in roots {
        let start = root.start.max(1);
        let end = root.end.min(lines.len());
        if start <= end {
            covered[start..=end].fill(true);
        }
    }

    let mut layout = Layout::default();
    // A run of consecutive uncovered comment lines, resolved when the run ends.
    let mut run: Option<(usize, usize)> = None;

    for (index, text) in lines.iter().enumerate() {
        let line = index + 1;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            layout.blank += 1;
        } else if trimmed.starts_with("//") {
            layout.comment += 1;
        } else {
            layout.code += 1;
        }

        if !covered[line] {
            layout.outside += 1;
            if trimmed.is_empty() {
                layout.outside_blank += 1;
            } else if trimmed.starts_with("//") {
                layout.outside_comment += 1;
            } else {
                layout.outside_code += 1;
            }
        }

        let is_stray_comment = !covered[line] && trimmed.starts_with("//");
        match (is_stray_comment, run) {
            (true, None) => run = Some((line, line)),
            (true, Some((start, _))) => run = Some((start, line)),
            (false, Some((start, end))) => {
                layout
                    .stray
                    .push(resolve_stray(&lines, roots, &covered, start, end));
                run = None;
            }
            (false, None) => {}
        }
    }
    if let Some((start, end)) = run {
        layout
            .stray
            .push(resolve_stray(&lines, roots, &covered, start, end));
    }

    layout
}

fn resolve_stray(
    lines: &[&str],
    roots: &[Entry],
    covered: &[bool],
    start: usize,
    end: usize,
) -> Stray {
    // A comment block directly above an item is that item's de-facto doc comment.
    let next = end + 1;
    let leads = if covered.get(next).copied().unwrap_or(false) {
        roots
            .iter()
            .find(|root| root.start == next)
            .map(|root| root.path.clone())
    } else {
        None
    };
    let text = lines
        .get(start - 1)
        .map(|line| pretty::cut(line.trim(), 130))
        .unwrap_or_default();
    Stray {
        start,
        end,
        text,
        leads,
    }
}

// ------------------------------------------------------------------ items

fn path_of(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}::{name}")
    }
}

fn item_entry(item: &Item, parent: &str, depth: usize, nested: bool) -> Entry {
    match item {
        Item::Fn(f) => fn_entry(
            f,
            Kind::Fn,
            &f.attrs,
            &f.vis,
            &f.sig,
            Some(&f.block),
            parent,
            depth,
            nested,
        ),

        Item::Mod(m) => {
            let name = m.ident.to_string();
            let child_parent = path_of(parent, &name);
            let mut children = Vec::new();
            if let Some((_, items)) = &m.content {
                for child in items {
                    children.push(item_entry(child, &child_parent, depth + 1, false));
                }
            }
            let mut e = leaf(Kind::Mod, name, vis_of(&m.vis), m, &m.attrs, parent, depth);
            e.children = children;
            e
        }

        Item::Impl(im) => {
            let (start, end) = pretty::bounds(im);
            let label = impl_label(im);
            let mut children: Vec<Entry> = im
                .items
                .iter()
                .map(|it| impl_item(it, &label, depth + 1))
                .collect();
            children.sort_by_key(|c| (c.start, c.end));
            let mut attrs = attrs_of(&im.attrs);
            attrs.is_unsafe = im.unsafety.is_some();
            Entry {
                kind: if im.trait_.is_some() {
                    Kind::TraitImpl
                } else {
                    Kind::Impl
                },
                path: path_of(parent, &label),
                name: label,
                vis: Vis::Private,
                start,
                end,
                attrs,
                sig: String::new(),
                recv: Recv::None,
                metrics: Metrics::default(),
                members: Vec::new(),
                children,
                depth,
                is_nested: nested,
            }
        }

        Item::Trait(t) => {
            let name = t.ident.to_string();
            let child_parent = path_of(parent, &name);
            let children: Vec<Entry> = t
                .items
                .iter()
                .map(|it| trait_item(it, &child_parent, depth + 1))
                .collect();
            let mut e = leaf(
                Kind::Trait,
                name.clone(),
                vis_of(&t.vis),
                t,
                &t.attrs,
                parent,
                depth,
            );
            e.sig = format!("trait {name}{}", generics_str(&t.generics));
            e.children = children;
            e
        }

        Item::TraitAlias(t) => {
            let mut e = leaf(
                Kind::TraitAlias,
                t.ident.to_string(),
                vis_of(&t.vis),
                t,
                &t.attrs,
                parent,
                depth,
            );
            e.sig = format!("trait {} = {}", t.ident, pretty::ts(&t.bounds));
            e
        }

        Item::Struct(s) => {
            let mut e = leaf(
                Kind::Struct,
                s.ident.to_string(),
                vis_of(&s.vis),
                s,
                &s.attrs,
                parent,
                depth,
            );
            e.members = members_of(&s.fields);
            e.sig = format!("struct {}{}", s.ident, generics_str(&s.generics));
            e
        }

        Item::Enum(en) => {
            let mut e = leaf(
                Kind::Enum,
                en.ident.to_string(),
                vis_of(&en.vis),
                en,
                &en.attrs,
                parent,
                depth,
            );
            e.members = en.variants.iter().map(variant_member).collect();
            e.sig = format!("enum {}{}", en.ident, generics_str(&en.generics));
            e
        }

        Item::Union(u) => {
            let mut e = leaf(
                Kind::Union,
                u.ident.to_string(),
                vis_of(&u.vis),
                u,
                &u.attrs,
                parent,
                depth,
            );
            e.members = named_fields(&u.fields);
            e.sig = format!("union {}{}", u.ident, generics_str(&u.generics));
            e
        }

        Item::Type(t) => {
            let mut e = leaf(
                Kind::TypeAlias,
                t.ident.to_string(),
                vis_of(&t.vis),
                t,
                &t.attrs,
                parent,
                depth,
            );
            e.sig = format!(
                "type {}{} = {}",
                t.ident,
                generics_str(&t.generics),
                pretty::ts(&t.ty)
            );
            e
        }

        Item::Const(c) => {
            let mut e = leaf(
                Kind::Const,
                c.ident.to_string(),
                vis_of(&c.vis),
                c,
                &c.attrs,
                parent,
                depth,
            );
            e.sig = format!("const {}: {}", c.ident, pretty::ts(&c.ty));
            e
        }

        Item::Static(s) => {
            let mut e = leaf(
                Kind::Static,
                s.ident.to_string(),
                vis_of(&s.vis),
                s,
                &s.attrs,
                parent,
                depth,
            );
            e.sig = format!(
                "static {}{}: {}",
                if matches!(s.mutability, syn::StaticMutability::Mut(_)) {
                    "mut "
                } else {
                    ""
                },
                s.ident,
                pretty::ts(&s.ty)
            );
            e
        }

        Item::Use(u) => {
            let mut name = String::new();
            if u.leading_colon.is_some() {
                name.push_str("::");
            }
            name.push_str(&pretty::use_tree(&u.tree));
            let line = pretty::bounds(u).0;
            let mut leaves = Vec::new();
            use_leaves(&u.tree, "", line, &mut leaves);
            let mut e = leaf(Kind::Use, name, vis_of(&u.vis), u, &u.attrs, parent, depth);
            e.members = leaves;
            e
        }

        Item::ExternCrate(ec) => {
            let name = match &ec.rename {
                Some((_, alias)) => format!("{} as {}", ec.ident, alias),
                None => ec.ident.to_string(),
            };
            let mut e = leaf(
                Kind::ExternCrate,
                name,
                vis_of(&ec.vis),
                ec,
                &ec.attrs,
                parent,
                depth,
            );
            e.sig = format!("extern crate {}", ec.ident);
            e
        }

        Item::ForeignMod(fm) => {
            let name = fm
                .abi
                .name
                .as_ref()
                .map(|n| n.value())
                .unwrap_or_else(|| "C".into());
            let children: Vec<Entry> = fm
                .items
                .iter()
                .map(|it| foreign_item(it, &format!("extern \"{name}\""), depth + 1))
                .collect();
            let mut e = leaf(
                Kind::ExternBlock,
                name,
                Vis::Private,
                fm,
                &fm.attrs,
                parent,
                depth,
            );
            e.attrs.is_unsafe = fm.unsafety.is_some();
            e.children = children;
            e
        }

        Item::Macro(m) => {
            let name = match &m.ident {
                Some(ident) => ident.to_string(),
                None => pretty::ts(&m.mac.path),
            };
            let mut e = leaf(Kind::Macro, name, Vis::Private, m, &m.attrs, parent, depth);
            e.sig = pretty::cut(&pretty::tokens(m.mac.tokens.clone()), 60);
            e
        }

        Item::Verbatim(ts) => verbatim(ts, parent, depth),

        other => verbatim(&other.to_token_stream(), parent, depth),
    }
}

fn impl_item(item: &ImplItem, parent: &str, depth: usize) -> Entry {
    match item {
        ImplItem::Fn(f) => fn_entry(
            f,
            Kind::Method,
            &f.attrs,
            &f.vis,
            &f.sig,
            Some(&f.block),
            parent,
            depth,
            false,
        ),
        ImplItem::Const(c) => {
            let mut e = leaf(
                Kind::AssocConst,
                c.ident.to_string(),
                vis_of(&c.vis),
                c,
                &c.attrs,
                parent,
                depth,
            );
            e.sig = format!("const {}: {}", c.ident, pretty::ts(&c.ty));
            e
        }
        ImplItem::Type(t) => {
            let mut e = leaf(
                Kind::AssocType,
                t.ident.to_string(),
                vis_of(&t.vis),
                t,
                &t.attrs,
                parent,
                depth,
            );
            e.sig = format!("type {} = {}", t.ident, pretty::ts(&t.ty));
            e
        }
        ImplItem::Macro(m) => {
            let name = match &m.mac.path.segments.last() {
                Some(s) => s.ident.to_string(),
                None => "macro".into(),
            };
            leaf(Kind::Macro, name, Vis::Private, m, &m.attrs, parent, depth)
        }
        ImplItem::Verbatim(ts) => verbatim(ts, parent, depth),
        other => verbatim(&other.to_token_stream(), parent, depth),
    }
}

fn trait_item(item: &TraitItem, parent: &str, depth: usize) -> Entry {
    match item {
        TraitItem::Fn(f) => {
            let name = f.sig.ident.to_string();
            let child_path = path_of(parent, &name);
            let recv = recv_of(&f.sig);
            let (start, end) = pretty::bounds(f);
            let mut attrs = attrs_of(&f.attrs);
            attrs.is_async = f.sig.asyncness.is_some();
            attrs.is_unsafe = f.sig.unsafety.is_some();
            let children = match &f.default {
                Some(block) => nested_items(block, &child_path, depth + 1),
                None => Vec::new(),
            };
            let metrics = match &f.default {
                Some(block) => metrics::measure(block),
                None => metrics::measure_signature(&f.sig),
            };
            Entry {
                kind: Kind::Method,
                name,
                path: child_path,
                vis: Vis::Private,
                start,
                end,
                attrs,
                sig: sig_string(&f.sig, &Visibility::Inherited, recv),
                recv,
                metrics,
                members: Vec::new(),
                children,
                depth,
                is_nested: false,
            }
        }
        TraitItem::Const(c) => {
            let mut e = leaf(
                Kind::AssocConst,
                c.ident.to_string(),
                Vis::Private,
                c,
                &c.attrs,
                parent,
                depth,
            );
            e.sig = format!("const {}: {}", c.ident, pretty::ts(&c.ty));
            e
        }
        TraitItem::Type(t) => {
            let mut e = leaf(
                Kind::AssocType,
                t.ident.to_string(),
                Vis::Private,
                t,
                &t.attrs,
                parent,
                depth,
            );
            e.sig = format!("type {}", t.ident);
            e
        }
        TraitItem::Macro(m) => leaf(
            Kind::Macro,
            pretty::ts(&m.mac.path),
            Vis::Private,
            m,
            &m.attrs,
            parent,
            depth,
        ),
        TraitItem::Verbatim(ts) => verbatim(ts, parent, depth),
        other => verbatim(&other.to_token_stream(), parent, depth),
    }
}

fn foreign_item(item: &ForeignItem, parent: &str, depth: usize) -> Entry {
    match item {
        ForeignItem::Fn(f) => {
            let mut e = leaf(
                Kind::Fn,
                f.sig.ident.to_string(),
                vis_of(&f.vis),
                f,
                &f.attrs,
                parent,
                depth,
            );
            e.sig = sig_string(&f.sig, &f.vis, Recv::None);
            e
        }
        ForeignItem::Static(s) => {
            let mut e = leaf(
                Kind::Static,
                s.ident.to_string(),
                vis_of(&s.vis),
                s,
                &s.attrs,
                parent,
                depth,
            );
            e.sig = format!("static {}: {}", s.ident, pretty::ts(&s.ty));
            e
        }
        ForeignItem::Type(t) => leaf(
            Kind::TypeAlias,
            t.ident.to_string(),
            vis_of(&t.vis),
            t,
            &t.attrs,
            parent,
            depth,
        ),
        ForeignItem::Macro(m) => leaf(
            Kind::Macro,
            pretty::ts(&m.mac.path),
            Vis::Private,
            m,
            &m.attrs,
            parent,
            depth,
        ),
        other => verbatim(&other.to_token_stream(), parent, depth),
    }
}

/// A function-like item: free function, method, or foreign function.
#[allow(clippy::too_many_arguments)]
fn fn_entry<T: ToTokens>(
    tokens: &T,
    kind: Kind,
    attrs: &[Attribute],
    vis: &Visibility,
    sig: &Signature,
    body: Option<&syn::Block>,
    parent: &str,
    depth: usize,
    nested: bool,
) -> Entry {
    let (start, end) = pretty::bounds(tokens);
    let recv = recv_of(sig);
    let name = sig.ident.to_string();
    let path = path_of(parent, &name);
    let mut digest = attrs_of(attrs);
    digest.is_async = sig.asyncness.is_some();
    digest.is_unsafe = sig.unsafety.is_some();
    let children = match body {
        Some(block) => nested_items(block, &path, depth + 1),
        None => Vec::new(),
    };
    let metrics = match body {
        Some(block) => metrics::measure(block),
        None => metrics::measure_signature(sig),
    };
    Entry {
        kind,
        name,
        path,
        vis: vis_of(vis),
        start,
        end,
        attrs: digest,
        sig: sig_string(sig, vis, recv),
        recv,
        metrics,
        members: Vec::new(),
        children,
        depth,
        is_nested: nested,
    }
}

/// Items declared inside a function body — they are real items and get their own rows.
fn nested_items(block: &syn::Block, parent: &str, depth: usize) -> Vec<Entry> {
    let mut out = Vec::new();
    for stmt in &block.stmts {
        if let Stmt::Item(item) = stmt {
            out.push(item_entry(item, parent, depth, true));
        }
    }
    out
}

fn verbatim(ts: &TokenStream, parent: &str, depth: usize) -> Entry {
    let (start, end) = pretty::bounds(ts);
    let name = pretty::cut(&pretty::tokens(ts.clone()), 70);
    Entry {
        kind: Kind::Verbatim,
        path: path_of(parent, &name),
        name,
        vis: Vis::Private,
        start,
        end,
        attrs: Attrs::default(),
        sig: String::new(),
        recv: Recv::None,
        metrics: Metrics::default(),
        members: Vec::new(),
        children: Vec::new(),
        depth,
        is_nested: false,
    }
}

fn inner_attr(attr: &Attribute) -> Entry {
    let (start, end) = pretty::bounds(attr);
    let path = attr_path(attr);
    let name = match (&attr.meta, path.as_str()) {
        (Meta::NameValue(nv), "doc") => match &nv.value {
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => format!("//! {}", pretty::cut(&s.value(), 110)),
            _ => "//!".into(),
        },
        (meta, _) => format!("#![{}]", pretty::meta(meta)),
    };
    Entry {
        kind: Kind::ModuleAttr,
        path: name.clone(),
        name,
        vis: Vis::Private,
        start,
        end,
        attrs: Attrs::default(),
        sig: String::new(),
        recv: Recv::None,
        metrics: Metrics::default(),
        members: Vec::new(),
        children: Vec::new(),
        depth: 0,
        is_nested: false,
    }
}

fn leaf<T: ToTokens>(
    kind: Kind,
    name: String,
    vis: Vis,
    tokens: &T,
    attrs: &[Attribute],
    parent: &str,
    depth: usize,
) -> Entry {
    let (start, end) = pretty::bounds(tokens);
    Entry {
        kind,
        path: path_of(parent, &name),
        name,
        vis,
        start,
        end,
        attrs: attrs_of(attrs),
        sig: String::new(),
        recv: Recv::None,
        metrics: Metrics::default(),
        members: Vec::new(),
        children: Vec::new(),
        depth,
        is_nested: false,
    }
}

// ------------------------------------------------------------------ pieces

fn impl_label(im: &syn::ItemImpl) -> String {
    let generics = generics_str(&im.generics);
    let self_ty = pretty::ts(&*im.self_ty);
    match &im.trait_ {
        Some((bang, path, _)) => format!(
            "impl{generics} {}{} for {self_ty}",
            if bang.is_some() { "!" } else { "" },
            pretty::ts(path)
        ),
        None => format!("impl{generics} {self_ty}"),
    }
}

fn generics_str(generics: &syn::Generics) -> String {
    if generics.params.is_empty() {
        String::new()
    } else {
        pretty::tokens(generics.to_token_stream())
    }
}

fn recv_of(sig: &Signature) -> Recv {
    match sig.inputs.first() {
        Some(FnArg::Receiver(r)) => {
            if r.reference.is_some() {
                if r.mutability.is_some() {
                    Recv::RefMut
                } else {
                    Recv::Ref
                }
            } else {
                Recv::Value
            }
        }
        _ => Recv::None,
    }
}

fn sig_string(sig: &Signature, vis: &Visibility, recv: Recv) -> String {
    let mut out = String::new();
    let vis = vis_of(vis);
    let vis = vis.as_str();
    if !vis.is_empty() {
        out.push_str(vis);
        out.push(' ');
    }
    if sig.constness.is_some() {
        out.push_str("const ");
    }
    if sig.asyncness.is_some() {
        out.push_str("async ");
    }
    if sig.unsafety.is_some() {
        out.push_str("unsafe ");
    }
    if let Some(abi) = &sig.abi {
        out.push_str("extern ");
        if let Some(name) = &abi.name {
            out.push_str(&format!("{:?} ", name.value()));
        }
    }
    out.push_str("fn ");
    out.push_str(&sig.ident.to_string());
    out.push_str(&generics_str(&sig.generics));
    out.push('(');
    let args: Vec<String> = sig
        .inputs
        .iter()
        .enumerate()
        .map(|(i, arg)| match arg {
            FnArg::Receiver(_) if i == 0 => recv.as_str().to_owned(),
            FnArg::Receiver(r) => pretty::cut(&pretty::ts(r), 40),
            FnArg::Typed(t) => arg_string(t),
        })
        .collect();
    out.push_str(&args.join(", "));
    out.push(')');
    if let ReturnType::Type(_, ty) = &sig.output {
        out.push_str(" -> ");
        out.push_str(&pretty::ts(&**ty));
    }
    if let Some(w) = &sig.generics.where_clause {
        out.push(' ');
        out.push_str(&pretty::tokens(w.to_token_stream()));
    }
    pretty::cut(&out, 220)
}

fn arg_string(arg: &PatType) -> String {
    let ty = pretty::ts(&*arg.ty);
    match &*arg.pat {
        Pat::Ident(p) => format!("{}: {ty}", p.ident),
        _ => ty,
    }
}

fn members_of(fields: &Fields) -> Vec<Member> {
    match fields {
        Fields::Named(named) => named_fields(named),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .map(|(i, f)| field_member(f, Some(format!(".{i}"))))
            .collect(),
        Fields::Unit => Vec::new(),
    }
}

fn named_fields(fields: &syn::FieldsNamed) -> Vec<Member> {
    fields
        .named
        .iter()
        .map(|f| {
            let name = f
                .ident
                .as_ref()
                .map(|i| i.to_string())
                .unwrap_or_else(|| "_".into());
            field_member(f, Some(name))
        })
        .collect()
}

fn field_member(field: &Field, name: Option<String>) -> Member {
    Member {
        kind: "field",
        name: name.unwrap_or_else(|| "_".into()),
        ty: pretty::ts(&field.ty),
        line: pretty::bounds(field).0,
        vis: vis_of(&field.vis),
        doc: attrs_of(&field.attrs).summary(90),
    }
}

fn variant_member(variant: &Variant) -> Member {
    let ty = match &variant.fields {
        Fields::Unit => String::new(),
        Fields::Unnamed(u) => format!(
            "({})",
            u.unnamed
                .iter()
                .map(|f| pretty::ts(&f.ty))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Fields::Named(n) => format!(
            "{{ {} }}",
            n.named
                .iter()
                .map(|f| format!(
                    "{}: {}",
                    f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                    pretty::ts(&f.ty)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    Member {
        kind: "variant",
        name: variant.ident.to_string(),
        ty,
        line: pretty::bounds(variant).0,
        vis: Vis::Private,
        doc: attrs_of(&variant.attrs).summary(90),
    }
}

fn use_leaves(tree: &UseTree, prefix: &str, line: usize, out: &mut Vec<Member>) {
    match tree {
        UseTree::Path(p) => use_leaves(&p.tree, &format!("{prefix}{}::", p.ident), line, out),
        UseTree::Name(n) => out.push(Member {
            kind: "import",
            name: format!("{prefix}{}", n.ident),
            ty: String::new(),
            line,
            vis: Vis::Private,
            doc: None,
        }),
        UseTree::Rename(r) => out.push(Member {
            kind: "alias",
            name: format!("{prefix}{}", r.ident),
            ty: format!("as {}", r.rename),
            line,
            vis: Vis::Private,
            doc: None,
        }),
        UseTree::Glob(_) => out.push(Member {
            kind: "glob",
            name: format!("{prefix}*"),
            ty: String::new(),
            line,
            vis: Vis::Private,
            doc: None,
        }),
        UseTree::Group(g) => {
            for item in &g.items {
                use_leaves(item, prefix, line, out);
            }
        }
    }
}

// ------------------------------------------------------------------ attributes

fn attr_path(attr: &Attribute) -> String {
    attr.path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn attrs_of(attrs: &[Attribute]) -> Attrs {
    let mut out = Attrs::default();
    for attr in attrs {
        let path = attr_path(attr);
        match path.as_str() {
            "doc" => {
                if let Meta::NameValue(nv) = &attr.meta {
                    if let Expr::Lit(ExprLit {
                        lit: Lit::Str(s), ..
                    }) = &nv.value
                    {
                        out.doc.push(s.value());
                    }
                }
            }
            "cfg" | "cfg_attr" => {
                let rendered = pretty::meta(&attr.meta);
                if rendered.contains("test") {
                    out.test = true;
                }
                out.cfg.push(rendered);
            }
            "derive" => {
                if let Meta::List(list) = &attr.meta {
                    for entry in pretty::tokens(list.tokens.clone()).split(", ") {
                        if !entry.is_empty() {
                            out.derives.push(entry.to_owned());
                        }
                    }
                }
            }
            "repr" => {
                if let Meta::List(list) = &attr.meta {
                    out.repr.push(pretty::tokens(list.tokens.clone()));
                }
            }
            "inline" => out.inline = true,
            "deprecated" => out.deprecated = true,
            "ignore" => out.ignore = true,
            _ if path == "test" || path.ends_with("::test") => out.test = true,
            _ => {}
        }
    }
    out
}

fn vis_of(vis: &Visibility) -> Vis {
    match vis {
        Visibility::Inherited => Vis::Private,
        Visibility::Public(_) => Vis::Pub,
        Visibility::Restricted(r) => {
            let path = r
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            match path.as_str() {
                "crate" => Vis::PubCrate,
                "super" => Vis::PubSuper,
                "self" => Vis::PubIn("pub(self)".into()),
                _ => Vis::PubIn(format!("pub(in {path})")),
            }
        }
    }
}
