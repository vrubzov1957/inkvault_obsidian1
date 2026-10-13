//! A tiny token-stream pretty-printer.
//!
//! `TokenStream::to_string()` renders `Vec < String >` and `crate :: foo :: { Bar , Baz }`,
//! which is unreadable in a table. This module re-joins the tokens with the spacing a
//! human would have written. It is deliberately shallow — it knows about types, paths,
//! signatures and attributes, not about expressions — and it never claims to be rustfmt.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::UseTree;

/// Pretty-print anything that converts to tokens.
pub fn ts(t: &impl ToTokens) -> String {
    tokens(t.to_token_stream())
}

/// Pretty-print a token stream.
pub fn tokens(stream: TokenStream) -> String {
    let toks: Vec<TokenTree> = stream.into_iter().collect();
    let mut out = String::new();
    for (i, cur) in toks.iter().enumerate() {
        let prev = if i == 0 { None } else { Some(&toks[i - 1]) };
        let next = toks.get(i + 1);
        if spaced(prev, cur, next) {
            out.push(' ');
        }
        push(&mut out, cur);
    }
    out
}

fn push(out: &mut String, t: &TokenTree) {
    match t {
        TokenTree::Group(g) => {
            let (open, close) = match g.delimiter() {
                Delimiter::Parenthesis => ("(", ")"),
                Delimiter::Bracket => ("[", "]"),
                Delimiter::Brace => ("{", "}"),
                Delimiter::None => ("", ""),
            };
            out.push_str(open);
            out.push_str(&tokens(g.stream()));
            out.push_str(close);
        }
        other => out.push_str(&other.to_string()),
    }
}

fn spaced(prev: Option<&TokenTree>, cur: &TokenTree, next: Option<&TokenTree>) -> bool {
    let prev = match prev {
        None => return false,
        Some(p) => p,
    };
    if let TokenTree::Punct(p) = cur {
        match p.as_char() {
            // Never preceded by a space.
            ':' | ',' | ';' | '.' | '?' | '>' | '<' | '#' => return false,
            // `foo!(..)` is a macro call; `-> !` is a never type.
            '!' => {
                if matches!(next, Some(TokenTree::Group(_))) {
                    return false;
                }
            }
            _ => {}
        }
    }
    if let TokenTree::Punct(p) = prev {
        match p.as_char() {
            // Never followed by a space.
            ':' | '.' | '#' | '&' | '<' | '\'' | '*' => return false,
            _ => {}
        }
    }
    // `foo(..)` / `foo[..]` / `Foo!(..)` hug their delimiter.
    if let TokenTree::Group(g) = cur {
        if matches!(g.delimiter(), Delimiter::Parenthesis | Delimiter::Bracket) {
            return false;
        }
    }
    true
}

/// A `use` tree as written: `crate::foo::{Bar, Baz as Q}`.
pub fn use_tree(tree: &UseTree) -> String {
    let mut out = String::new();
    write_use_tree(tree, &mut out);
    out
}

fn write_use_tree(tree: &UseTree, out: &mut String) {
    match tree {
        UseTree::Path(p) => {
            out.push_str(&p.ident.to_string());
            out.push_str("::");
            write_use_tree(&p.tree, out);
        }
        UseTree::Name(n) => out.push_str(&n.ident.to_string()),
        UseTree::Rename(r) => {
            out.push_str(&r.ident.to_string());
            out.push_str(" as ");
            out.push_str(&r.rename.to_string());
        }
        UseTree::Glob(_) => out.push('*'),
        UseTree::Group(g) => {
            out.push('{');
            for (i, item) in g.items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_use_tree(item, out);
            }
            out.push('}');
        }
    }
}

/// A `Meta` as written: `cfg(test)`, `derive(Clone, Copy)`, `doc = "x"`, `inline`.
pub fn meta(meta: &syn::Meta) -> String {
    match meta {
        syn::Meta::Path(p) => tokens(p.to_token_stream()),
        syn::Meta::List(l) => format!(
            "{}({})",
            tokens(l.path.to_token_stream()),
            tokens(l.tokens.clone())
        ),
        syn::Meta::NameValue(nv) => {
            format!(
                "{} = {}",
                tokens(nv.path.to_token_stream()),
                tokens(nv.value.to_token_stream())
            )
        }
    }
}

/// Flatten whitespace and cut to `max` characters, marking the cut with `…`.
pub fn cut(s: &str, max: usize) -> String {
    let flat = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let cut: String = flat.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// Wrap in a code span, using a fence long enough to survive backticks in `s`.
pub fn code(s: &str) -> String {
    let longest = s
        .split(|c| c != '`')
        .map(|run| run.len())
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    if s.contains('\n') {
        return format!("{fence}{}{fence}", s.replace('\n', " "));
    }
    format!("{fence}{s}{fence}")
}

/// The 1-based first and last line of a token tree, taken from the spans of its
/// tokens.
///
/// `syn`'s fallback spans carry real line numbers because the file is parsed from
/// text, but no token carries the span of a whole item — so the range is the
/// minimum and maximum over every token, groups included. Returns `(0, 0)` when no
/// token has a location, which is the honest answer rather than a guess.
pub fn bounds<T: ToTokens>(t: &T) -> (usize, usize) {
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    bounds_into(t.to_token_stream(), &mut lo, &mut hi);
    if hi == 0 {
        (0, 0)
    } else {
        (lo, hi)
    }
}

fn bounds_into(stream: TokenStream, lo: &mut usize, hi: &mut usize) {
    for tt in stream {
        let span = tt.span();
        let start = span.start().line;
        let end = span.end().line;
        if start != 0 {
            *lo = (*lo).min(start);
            *hi = (*hi).max(end.max(start));
        }
        if let TokenTree::Group(g) = &tt {
            bounds_into(g.stream(), lo, hi);
        }
    }
}
