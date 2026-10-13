//! Per-function body metrics, measured with `syn`'s visitor.
//!
//! Everything here is a count of syntactic nodes. Nothing is inferred about types or
//! runtime behaviour, and nested items (a `fn` declared inside another `fn`) are not
//! descended into — they are separate nodes of the map with their own metrics.

use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::{
    BinOp, Block, Expr, ExprAssign, ExprBinary, ExprCall, ExprField, ExprMethodCall, ExprPath,
    Item, Local, Macro,
};

use crate::model::{Metrics, Site};
use crate::pretty;

/// Measure a function body.
pub fn measure(block: &Block) -> Metrics {
    let mut body = Body {
        m: Metrics {
            stmts: block.stmts.len(),
            ..Metrics::default()
        },
        depth: 0,
        in_assign_lhs: false,
        self_calls: BTreeSet::new(),
        self_ty_calls: BTreeSet::new(),
        bare_calls: BTreeSet::new(),
        other_calls: BTreeSet::new(),
    };
    body.visit_block(block);
    body.finish();
    body.m
}

/// Measure a signature alone, for a trait method with no body.
pub fn measure_signature(sig: &syn::Signature) -> Metrics {
    let mut body = Body {
        m: Metrics::default(),
        depth: 0,
        in_assign_lhs: false,
        self_calls: BTreeSet::new(),
        self_ty_calls: BTreeSet::new(),
        bare_calls: BTreeSet::new(),
        other_calls: BTreeSet::new(),
    };
    body.visit_signature(sig);
    body.finish();
    body.m
}

struct Body {
    m: Metrics,
    depth: usize,
    /// Set while walking the left-hand side of an assignment, so `self.x = 1` counts
    /// as a write and not as a read.
    in_assign_lhs: bool,
    self_calls: BTreeSet<String>,
    self_ty_calls: BTreeSet<String>,
    bare_calls: BTreeSet<String>,
    other_calls: BTreeSet<String>,
}

impl Body {
    fn finish(&mut self) {
        self.m.calls_self = self.self_calls.iter().cloned().collect();
        self.m.calls_self_ty = self.self_ty_calls.iter().cloned().collect();
        self.m.calls_bare = self.bare_calls.iter().cloned().collect();
        self.m.calls_other = self.other_calls.iter().cloned().collect();
        let mut union: BTreeSet<String> = self.self_calls.clone();
        union.extend(self.self_ty_calls.iter().cloned());
        union.extend(self.bare_calls.iter().cloned());
        union.extend(self.other_calls.iter().cloned());
        self.m.calls = union.into_iter().collect();
    }

    fn enter(&mut self, nested: bool) {
        if nested {
            self.depth += 1;
            if self.depth > self.m.max_depth {
                self.m.max_depth = self.depth;
            }
        }
    }

    fn leave(&mut self, nested: bool) {
        if nested {
            self.depth -= 1;
        }
    }

    fn note_macro(&mut self, mac: &Macro) {
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let panicky = matches!(
            name.as_str(),
            "panic"
                | "unreachable"
                | "todo"
                | "unimplemented"
                | "assert"
                | "assert_eq"
                | "assert_ne"
                | "debug_assert"
                | "debug_assert_eq"
                | "debug_assert_ne"
        );
        if panicky {
            let (start, end) = pretty::bounds(mac);
            self.m.panic_sites.push(Site {
                start,
                end,
                label: format!("{name}!"),
            });
        }
    }

    /// Record a call whose callee is written as a path: `Self::foo` belongs to this type,
    /// `crate::foo` / `super::foo` / `foo` name a free function.
    fn note_path_call(&mut self, path: &syn::Path) {
        let first = path
            .segments
            .first()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let last = match path.segments.last() {
            Some(last) => last.ident.to_string(),
            None => return,
        };
        if first == "Self" {
            self.self_ty_calls.insert(last);
        } else {
            self.bare_calls.insert(last);
        }
    }

    fn walk_assign_target(&mut self, target: &Expr) {
        let previous = self.in_assign_lhs;
        self.in_assign_lhs = true;
        self.visit_expr(target);
        self.in_assign_lhs = previous;
    }
}

fn is_self(e: &Expr) -> bool {
    matches!(e, Expr::Path(p) if p.path.is_ident("self"))
}

fn is_assign_op(op: &BinOp) -> bool {
    matches!(
        op,
        BinOp::AddAssign(_)
            | BinOp::SubAssign(_)
            | BinOp::MulAssign(_)
            | BinOp::DivAssign(_)
            | BinOp::RemAssign(_)
            | BinOp::BitXorAssign(_)
            | BinOp::BitAndAssign(_)
            | BinOp::BitOrAssign(_)
            | BinOp::ShlAssign(_)
            | BinOp::ShrAssign(_)
    )
}

fn is_nesting(e: &Expr) -> bool {
    matches!(
        e,
        Expr::If(_)
            | Expr::Match(_)
            | Expr::Loop(_)
            | Expr::While(_)
            | Expr::ForLoop(_)
            | Expr::Closure(_)
            | Expr::Block(_)
            | Expr::Async(_)
            | Expr::TryBlock(_)
            | Expr::Unsafe(_)
    )
}

impl<'ast> Visit<'ast> for Body {
    /// A nested item is its own node of the map; do not fold it into this body.
    fn visit_item(&mut self, _item: &'ast Item) {}

    fn visit_local(&mut self, local: &'ast Local) {
        self.m.lets += 1;
        syn::visit::visit_local(self, local);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        self.note_macro(mac);
    }

    fn visit_expr(&mut self, e: &'ast Expr) {
        let nested = is_nesting(e);
        self.enter(nested);
        match e {
            Expr::If(_) => self.m.ifs += 1,
            Expr::Match(m) => {
                self.m.matches += 1;
                self.m.match_arms += m.arms.len();
            }
            Expr::Loop(_) | Expr::While(_) | Expr::ForLoop(_) => self.m.loops += 1,
            Expr::Closure(_) => self.m.closures += 1,
            Expr::Await(_) => self.m.awaits += 1,
            Expr::Return(_) => self.m.returns += 1,
            Expr::Unsafe(u) => {
                let (start, end) = pretty::bounds(u);
                self.m.unsafe_sites.push(Site {
                    start,
                    end,
                    label: "unsafe".into(),
                });
            }
            _ => {}
        }
        syn::visit::visit_expr(self, e);
        self.leave(nested);
    }

    fn visit_expr_assign(&mut self, a: &'ast ExprAssign) {
        self.walk_assign_target(&a.left);
        self.visit_expr(&a.right);
    }

    fn visit_expr_binary(&mut self, b: &'ast ExprBinary) {
        if is_assign_op(&b.op) {
            self.walk_assign_target(&b.left);
            self.visit_expr(&b.right);
            return;
        }
        syn::visit::visit_expr_binary(self, b);
    }

    fn visit_expr_field(&mut self, f: &'ast ExprField) {
        if is_self(&f.base) {
            if self.in_assign_lhs {
                self.m.self_writes += 1;
            } else {
                self.m.self_reads += 1;
            }
        }
        syn::visit::visit_expr_field(self, f);
    }

    fn visit_expr_method_call(&mut self, c: &'ast ExprMethodCall) {
        let name = c.method.to_string();
        if name == "unwrap" || name == "expect" {
            self.m.unwraps += 1;
        }
        if is_self(&c.receiver) {
            self.self_calls.insert(name);
        } else {
            self.other_calls.insert(name);
        }
        syn::visit::visit_expr_method_call(self, c);
    }

    fn visit_expr_call(&mut self, c: &'ast ExprCall) {
        if let Expr::Path(p) = &*c.func {
            self.note_path_call(&p.path);
        }
        syn::visit::visit_expr_call(self, c);
    }

    fn visit_expr_path(&mut self, p: &'ast ExprPath) {
        // A path used as a value: `cx.listener(Self::handle_key)` — the gpui callback
        // idiom, and the only place an internal function is named without being called.
        let segments = &p.path.segments;
        if segments.len() >= 2 {
            let first = segments
                .first()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            if matches!(first.as_str(), "Self" | "self" | "crate" | "super") {
                self.note_path_call(&p.path);
            }
        }
        syn::visit::visit_expr_path(self, p);
    }
}
