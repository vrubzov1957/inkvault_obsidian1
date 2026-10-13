//! A name-level call graph over one file.
//!
//! # What this is, and what it is not
//!
//! Edges come from names, with one deliberate restriction that removes most of the noise:
//!
//! * `self.foo(..)` becomes an edge to a **method** named `foo` — a receiver of `self` can
//!   only be a method of this type, so `self.render()` cannot be mistaken for someone
//!   else's `render`.
//! * `foo(..)`, `Self::foo` and `crate::foo` become edges to any item named `foo` — a free
//!   or associated function.
//! * `x.foo(..)` on a receiver that is not `self` becomes **no edge at all**. Which type it
//!   lands on cannot be known without resolving types, and treating it as an edge is what
//!   makes a name-level graph claim that a `len` defined in this file is called 165 times
//!   when every one of those calls is `Vec::len`. They are counted, and reported as
//!   unresolved, but they do not draw edges.
//!
//! No type resolution is performed, so an edge can still be wrong when two items share a
//! name. Collisions are reported so the reader can judge. Trait methods called through the
//! trait (`Render::render`) and items reached from other modules produce no edge at all.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Entry, Recv};

/// One function or method, plus the edges touching it.
pub struct Graph<'a> {
    /// Every function and method in the file, in file order.
    pub nodes: Vec<&'a Entry>,
    /// Name → node indices. More than one index means a collision.
    pub by_name: BTreeMap<String, Vec<usize>>,
    /// `callers[i]` — distinct nodes that call node `i`.
    pub callers: Vec<Vec<usize>>,
    /// `callees[i]` — distinct callee names that exist in this file.
    pub callees: Vec<Vec<String>>,
    /// Weakly connected components, largest first.
    pub components: Vec<Vec<usize>>,
}

impl<'a> Graph<'a> {
    pub fn build(all: &[&'a Entry]) -> Graph<'a> {
        let mut nodes: Vec<&Entry> = all.iter().copied().filter(|e| e.kind.is_fn()).collect();
        nodes.sort_by_key(|e| (e.start, e.end));

        let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, node) in nodes.iter().enumerate() {
            by_name.entry(node.name.clone()).or_default().push(i);
        }

        let mut callers: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
        let mut callees: Vec<Vec<String>> = vec![Vec::new(); nodes.len()];
        let mut union = Union::new(nodes.len());

        for (i, node) in nodes.iter().enumerate() {
            let mut resolved: BTreeSet<String> = BTreeSet::new();
            // `self.foo(..)` can only be a method of this type, so it may only land on a
            // method — not on a free function that happens to share the name.
            for name in &node.metrics.calls_self {
                let targets = match by_name.get(name) {
                    Some(targets) => targets,
                    None => continue,
                };
                resolved.insert(name.clone());
                for &target in targets {
                    if target != i && nodes[target].recv != Recv::None {
                        callers[target].push(i);
                        union.join(i, target);
                    }
                }
            }
            // `Self::foo` belongs to this type, so it may only land on an item with the
            // same owner — four `new` constructors do not each claim every `Self::new(..)`.
            for name in &node.metrics.calls_self_ty {
                let targets = match by_name.get(name) {
                    Some(targets) => targets,
                    None => continue,
                };
                resolved.insert(name.clone());
                for &target in targets {
                    if target != i && nodes[target].parent() == node.parent() {
                        callers[target].push(i);
                        union.join(i, target);
                    }
                }
            }
            // `foo(..)` / `crate::foo` / `super::foo` — a free or associated function.
            for name in &node.metrics.calls_bare {
                let targets = match by_name.get(name) {
                    Some(targets) => targets,
                    None => continue,
                };
                resolved.insert(name.clone());
                for &target in targets {
                    if target != i {
                        callers[target].push(i);
                        union.join(i, target);
                    }
                }
            }
            callees[i] = resolved.into_iter().collect();
        }

        for list in callers.iter_mut() {
            list.sort_unstable();
            list.dedup();
        }

        Graph {
            nodes,
            by_name,
            callers,
            callees,
            components: union.components(),
        }
    }

    pub fn in_degree(&self, i: usize) -> usize {
        self.callers[i].len()
    }

    pub fn out_degree(&self, i: usize) -> usize {
        self.callees[i].len()
    }

    /// True when the node's name is defined more than once in the file, which makes its
    /// in-degree an artefact of the collision rather than a fact about the code.
    ///
    /// Definitions that all carry a *different* `cfg` are not counted as ambiguous: a
    /// `#[cfg(windows)]` / `#[cfg(not(windows))]` pair is one function per target, not two
    /// functions. The predicates are not evaluated — only the fact that they differ.
    pub fn is_ambiguous(&self, i: usize) -> bool {
        let definitions = match self.by_name.get(&self.nodes[i].name) {
            Some(definitions) if definitions.len() > 1 => definitions,
            _ => return false,
        };
        !self.is_cfg_alternatives(definitions)
    }

    fn is_cfg_alternatives(&self, definitions: &[usize]) -> bool {
        let mut seen = BTreeSet::new();
        for &i in definitions {
            let cfg = &self.nodes[i].attrs.cfg;
            if cfg.is_empty() {
                return false;
            }
            seen.insert(cfg.join(" && "));
        }
        seen.len() == definitions.len()
    }

    /// Whether the name's several definitions are `cfg` alternatives.
    pub fn is_cfg_pair(&self, name: &str) -> bool {
        match self.by_name.get(name) {
            Some(definitions) if definitions.len() > 1 => self.is_cfg_alternatives(definitions),
            _ => false,
        }
    }

    /// Nodes called by at least `min` distinct callers, most-called first.
    ///
    /// Ambiguous names are excluded: with four `new`s in the file, "called by 82 items"
    /// describes the name, not any of the four functions.
    pub fn hubs(&self, min: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.in_degree(i) >= min && !self.is_ambiguous(i))
            .collect();
        out.sort_by(|&a, &b| {
            self.in_degree(b)
                .cmp(&self.in_degree(a))
                .then_with(|| self.nodes[a].start.cmp(&self.nodes[b].start))
        });
        out
    }

    /// Ambiguous nodes that would have ranked as hubs — reported, not ranked.
    pub fn ambiguous_hubs(&self, min: usize) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&i| self.in_degree(i) >= min && self.is_ambiguous(i))
            .collect()
    }

    /// Nodes that reach at least `min` distinct internal functions.
    pub fn orchestrators(&self, min: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.out_degree(i) >= min)
            .collect();
        out.sort_by(|&a, &b| {
            self.out_degree(b)
                .cmp(&self.out_degree(a))
                .then_with(|| self.nodes[a].start.cmp(&self.nodes[b].start))
        });
        out
    }

    /// Nodes with no edge in either direction.
    pub fn isolated(&self) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&i| self.in_degree(i) == 0 && self.out_degree(i) == 0)
            .collect()
    }

    /// Names defined more than once in the file.
    pub fn collisions(&self) -> Vec<(&str, &[usize])> {
        self.by_name
            .iter()
            .filter(|(_, v)| v.len() > 1)
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect()
    }

    /// Components with at least `min` members, largest first.
    pub fn clusters(&self, min: usize) -> Vec<&[usize]> {
        self.components
            .iter()
            .filter(|c| c.len() >= min)
            .map(|c| c.as_slice())
            .collect()
    }
}

struct Union {
    parent: Vec<usize>,
}

impl Union {
    fn new(n: usize) -> Union {
        Union {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    fn join(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[ra] = rb;
        }
    }

    fn components(mut self) -> Vec<Vec<usize>> {
        let mut grouped: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for x in 0..self.parent.len() {
            let root = self.find(x);
            grouped.entry(root).or_default().push(x);
        }
        let mut out: Vec<Vec<usize>> = grouped.into_values().collect();
        for members in out.iter_mut() {
            members.sort_unstable_by_key(|&i| i);
        }
        out.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        out
    }
}
