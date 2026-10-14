//! The per-thread token cache and the facts it stores (handbook §8.1, §7.10).
//!
//! The cache holds **dictionary facts only**: whether a token is out of vocabulary and which
//! candidates the dictionary accepted for it. It never holds a score, a vault frequency or a
//! decision, which is what makes the engine's result independent of whether the cache was warm —
//! the determinism requirement of handbook §7.10 is satisfied by what is *absent* from this type.

use super::candidates::candidates_for;
use super::dictionaries::Dictionaries;
use super::oov::is_oov;
use super::policy::TOKEN_CACHE_ENTRIES;
use super::token::Script;
use std::collections::HashMap;

/// What kind of edit produced a candidate (handbook §7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EditKind {
    /// An adjacent transposition or a keyboard-layout remap. These are the typos a user is most
    /// likely to have made by accident, so they score higher (`E = 1000`).
    Structural,
    /// A deletion, an insertion or a substitution (`E = 600`).
    Other,
}

/// One word the dictionary accepts as a correction, in the form it would be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub form: String,
    pub edit: EditKind,
}

/// Everything the dictionary can say about one token.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TokenFacts {
    /// True when neither the lowercase form nor its capitalised variant is in the dictionary.
    ///
    /// A token whose language is not part of this build also reports `false`: with no dictionary to
    /// judge it, the token is left alone (handbook §18.3).
    pub oov_by_dictionary: bool,
    /// The accepted candidates, sorted by form. Empty for a token the dictionary accepts.
    pub candidates: Vec<Candidate>,
}

impl TokenFacts {
    /// Ask the dictionaries about `token`, generating candidates only when the token is unknown.
    ///
    /// Generating candidates for a word the dictionary already accepts would be wasted work on every
    /// keystroke, which is why handbook §7.4(d) makes this the only place the generator is reached.
    #[must_use]
    pub fn compute(token: &str, script: Script, dicts: &Dictionaries) -> Self {
        if !is_oov(token, script, dicts) {
            return Self::default();
        }
        Self {
            oov_by_dictionary: true,
            candidates: candidates_for(token, script, dicts),
        }
    }
}

struct Node {
    key: (Script, String),
    facts: TokenFacts,
    prev: Option<usize>,
    next: Option<usize>,
}

/// A bounded least-recently-used cache of [`TokenFacts`], keyed by the token **exactly as written**.
///
/// The key includes the token's case because the stored candidates are already case-restored to it:
/// `Smaple` and `smaple` are the same dictionary question but not the same answer.
pub struct TokenCache {
    index: HashMap<(Script, String), usize>,
    nodes: Vec<Option<Node>>,
    free: Vec<usize>,
    /// Most recently used.
    head: Option<usize>,
    /// Least recently used; the eviction victim.
    tail: Option<usize>,
    capacity: usize,
}

impl Default for TokenCache {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenCache {
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity(TOKEN_CACHE_ENTRIES)
    }

    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            index: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: None,
            tail: None,
            capacity: capacity.max(1),
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.index.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// The facts for `token`, computing and storing them on a miss.
    pub fn get_or_compute(
        &mut self,
        token: &str,
        script: Script,
        dicts: &Dictionaries,
    ) -> &TokenFacts {
        let key = (script, token.to_owned());
        if let Some(&slot) = self.index.get(&key) {
            self.touch(slot);
            return &self.nodes[slot].as_ref().expect("a live slot").facts;
        }
        let facts = TokenFacts::compute(token, script, dicts);
        let slot = self.insert(key, facts);
        &self.nodes[slot].as_ref().expect("a live slot").facts
    }

    /// Move a live slot to the head of the recency list.
    fn touch(&mut self, slot: usize) {
        if self.head == Some(slot) {
            return;
        }
        let (prev, next) = {
            let node = self.nodes[slot].as_ref().expect("a live slot");
            (node.prev, node.next)
        };
        if let Some(prev) = prev {
            self.nodes[prev].as_mut().expect("a live slot").next = next;
        }
        if let Some(next) = next {
            self.nodes[next].as_mut().expect("a live slot").prev = prev;
        } else {
            self.tail = prev;
        }
        let old_head = self.head;
        self.nodes[slot].as_mut().expect("a live slot").prev = None;
        self.nodes[slot].as_mut().expect("a live slot").next = old_head;
        if let Some(old_head) = old_head {
            self.nodes[old_head].as_mut().expect("a live slot").prev = Some(slot);
        }
        self.head = Some(slot);
        if self.tail.is_none() {
            self.tail = Some(slot);
        }
    }

    /// Insert a new node, evicting the least recently used entry when the cache is full.
    fn insert(&mut self, key: (Script, String), facts: TokenFacts) -> usize {
        if self.index.len() >= self.capacity
            && let Some(victim) = self.tail
        {
            self.evict(victim);
        }
        let node = Node {
            key: key.clone(),
            facts,
            prev: None,
            next: self.head,
        };
        let slot = match self.free.pop() {
            Some(slot) => {
                self.nodes[slot] = Some(node);
                slot
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        };
        if let Some(head) = self.head {
            self.nodes[head].as_mut().expect("a live slot").prev = Some(slot);
        }
        self.head = Some(slot);
        if self.tail.is_none() {
            self.tail = Some(slot);
        }
        self.index.insert(key, slot);
        slot
    }

    fn evict(&mut self, slot: usize) {
        let node = self.nodes[slot].take().expect("a live slot");
        self.index.remove(&node.key);
        let prev = node.prev;
        let next = node.next;
        if let Some(prev) = prev {
            self.nodes[prev].as_mut().expect("a live slot").next = next;
        }
        if let Some(next) = next {
            self.nodes[next].as_mut().expect("a live slot").prev = prev;
        }
        if self.head == Some(slot) {
            self.head = next;
        }
        if self.tail == Some(slot) {
            self.tail = prev;
        }
        self.free.push(slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_cache_evicts_the_least_recently_used_entry() {
        let mut cache = TokenCache::with_capacity(2);
        let dicts = Dictionaries::empty_for_tests();
        let script = Script::Latin;
        cache.get_or_compute("alpha", script, &dicts);
        cache.get_or_compute("bravo", script, &dicts);
        // Touching `alpha` makes `bravo` the victim.
        cache.get_or_compute("alpha", script, &dicts);
        cache.get_or_compute("charlie", script, &dicts);
        assert_eq!(cache.len(), 2);
        assert!(cache.index.contains_key(&(script, "alpha".to_owned())));
        assert!(cache.index.contains_key(&(script, "charlie".to_owned())));
        assert!(!cache.index.contains_key(&(script, "bravo".to_owned())));
    }

    #[test]
    fn a_repeated_token_is_computed_once_and_the_answer_is_stable() {
        let mut cache = TokenCache::new();
        let dicts = Dictionaries::empty_for_tests();
        let first = cache
            .get_or_compute("тчерез", Script::Cyrillic, &dicts)
            .clone();
        let second = cache
            .get_or_compute("тчерез", Script::Cyrillic, &dicts)
            .clone();
        assert_eq!(first, second);
        assert_eq!(cache.len(), 1);
    }
}
