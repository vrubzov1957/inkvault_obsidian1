use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

const MAX_DELETE_DISTANCE: usize = 2;
/// Safety cap, not a product SLO. Crossing it disables typo correction and leaves raw/layout
/// search available. Real budgets are selected from the iteration benchmark data.
const MAX_DELETE_KEYS: usize = 750_000;
const MAX_POSTINGS: usize = 2_000_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct CorrectionBuildStats {
    pub terms: usize,
    pub delete_keys: usize,
    pub postings: usize,
    /// False means corpus/layout evidence is still usable but typo candidates are disabled.
    pub typo_enabled: bool,
    /// Whether the numbers above describe a delete index that has been built.
    ///
    /// The delete index is built on the first typo query, not when the snapshot is made (ADR-0235), so
    /// before that point `delete_keys`/`postings` are `0` because nothing has been counted — not because
    /// there is nothing to count. Without this flag the two cases would read the same in the log.
    pub deletes_built: bool,
}

#[derive(Clone, Debug)]
pub struct CorrectionTerm {
    pub text: String,
    pub document_frequency: u32,
    pub privileged: bool,
    /// Whether this corpus term is allowed to participate in typo candidate generation.
    /// Exact evidence is intentionally broader so rare body terms can still prove a
    /// deterministic keyboard-layout remap without making typo correction noisy.
    pub typo_candidate: bool,
}

/// The symmetric-delete index: `term-with-two-characters-deleted → corpus term indices`.
///
/// Built on demand because it is the expensive half of a snapshot — for the reader's 122 k-term vault
/// it is up to 750 k keys, each a `String` plus a `Vec<usize>` — and most sessions never ask a typo
/// question at all. Building it eagerly meant paying that on every rebuild, and a rebuild happens on
/// every search request that observes a new index version (ADR-0235).
#[derive(Clone, Debug, Default)]
struct DeleteIndex {
    by_delete: HashMap<String, Vec<usize>>,
    postings: usize,
    typo_enabled: bool,
}

#[derive(Clone, Debug)]
pub struct CorrectionSnapshot {
    /// Every term, sorted by `text` — which is also the exact-evidence index. There used to be a second
    /// `HashMap<String, usize>` holding a clone of every one of these strings; the sort order makes it
    /// redundant, and a binary search answers the same question from the one copy (ADR-0235).
    terms: Vec<CorrectionTerm>,
    deletes: OnceLock<DeleteIndex>,
    max_delete_keys: usize,
    max_postings: usize,
}

impl Default for CorrectionSnapshot {
    fn default() -> Self {
        Self {
            terms: Vec::new(),
            deletes: OnceLock::new(),
            max_delete_keys: MAX_DELETE_KEYS,
            max_postings: MAX_POSTINGS,
        }
    }
}

impl CorrectionSnapshot {
    pub fn build(terms: Vec<CorrectionTerm>) -> Result<Self, String> {
        Self::build_with_limits(terms, MAX_DELETE_KEYS, MAX_POSTINGS)
    }

    fn build_with_limits(
        mut terms: Vec<CorrectionTerm>,
        max_delete_keys: usize,
        max_postings: usize,
    ) -> Result<Self, String> {
        terms.sort_by(|left, right| left.text.cmp(&right.text));
        terms.dedup_by(|left, right| {
            if left.text == right.text {
                left.document_frequency = left.document_frequency.max(right.document_frequency);
                left.privileged |= right.privileged;
                left.typo_candidate |= right.typo_candidate;
                true
            } else {
                false
            }
        });
        Ok(Self {
            terms,
            deletes: OnceLock::new(),
            max_delete_keys,
            max_postings,
        })
    }

    /// The corpus statistics. Before the first typo query this reports the term count and
    /// `deletes_built: false`; the delete numbers arrive with the build.
    #[must_use]
    pub fn stats(&self) -> CorrectionBuildStats {
        let built = self.deletes.get();
        CorrectionBuildStats {
            terms: self.terms.len(),
            delete_keys: built.map_or(0, |index| index.by_delete.len()),
            postings: built.map_or(0, |index| index.postings),
            typo_enabled: built.is_none_or(|index| index.typo_enabled),
            deletes_built: built.is_some(),
        }
    }

    /// The index of `needle` in `terms`, which is sorted by text. `None` for a term the corpus lacks.
    fn term_index(&self, needle: &str) -> Option<usize> {
        self.terms
            .binary_search_by(|term| term.text.as_str().cmp(needle))
            .ok()
    }

    #[must_use]
    pub fn evidence(&self, token: &str) -> Option<&CorrectionTerm> {
        self.term_index(&token.to_lowercase())
            .and_then(|index| self.terms.get(index))
    }

    /// The delete index, built on first use. One build per snapshot: the snapshot is shared behind an
    /// `Arc`, and `OnceLock` is what makes "the first typo query pays" safe with a second reader.
    fn delete_index(&self) -> &DeleteIndex {
        self.deletes.get_or_init(|| {
            let mut by_delete: HashMap<String, Vec<usize>> = HashMap::new();
            let mut postings = 0usize;
            let mut typo_enabled = true;
            'terms: for (index, term) in self.terms.iter().enumerate() {
                if !term.typo_candidate {
                    continue;
                }
                for deleted in delete_variants(&term.text, MAX_DELETE_DISTANCE) {
                    if by_delete.len() >= self.max_delete_keys && !by_delete.contains_key(&deleted)
                    {
                        typo_enabled = false;
                        break 'terms;
                    }
                    let list = by_delete.entry(deleted).or_default();
                    if list.last().copied() != Some(index) {
                        list.push(index);
                        postings += 1;
                        if postings > self.max_postings {
                            typo_enabled = false;
                            break 'terms;
                        }
                    }
                }
            }
            if !typo_enabled {
                // The exact corpus map is cheap and is also the evidence source for deterministic
                // keyboard-layout remapping. If the symmetric-delete structure exceeds its safety
                // budget, discard only typo postings so search degrades to raw/layout-only as the
                // Smart Search contract requires.
                by_delete.clear();
                postings = 0;
            }
            DeleteIndex {
                by_delete,
                postings,
                typo_enabled,
            }
        })
    }

    #[must_use]
    pub fn best_candidate(&self, token: &str, max_distance: usize) -> Option<&CorrectionTerm> {
        let token = token.to_lowercase();
        let deletes = self.delete_index();
        if !deletes.typo_enabled {
            return None;
        }
        let mut candidates = HashSet::<usize>::new();
        if let Some(index) = self.term_index(&token) {
            candidates.insert(index);
        }
        // A missing-character typo can itself be one of a dictionary term's delete keys
        // (`architecture` -> `archtecture`), so probe the raw token before generating its own
        // deletes. Conversely, an extra-character typo may reduce directly to an exact term.
        if let Some(indices) = deletes.by_delete.get(&token) {
            candidates.extend(indices.iter().copied());
        }
        for deleted in delete_variants(&token, max_distance.min(MAX_DELETE_DISTANCE)) {
            if let Some(index) = self.term_index(&deleted) {
                candidates.insert(index);
            }
            if let Some(indices) = deletes.by_delete.get(&deleted) {
                candidates.extend(indices.iter().copied());
            }
        }

        let mut ranked = candidates
            .into_iter()
            .filter_map(|index| self.terms.get(index))
            .filter(|candidate| candidate.typo_candidate)
            .filter_map(|candidate| {
                let distance = damerau_levenshtein(&token, &candidate.text);
                (distance <= max_distance).then_some((distance, candidate))
            })
            .collect::<Vec<_>>();
        ranked.sort_by(|(left_distance, left), (right_distance, right)| {
            left_distance
                .cmp(right_distance)
                .then_with(|| right.privileged.cmp(&left.privileged))
                .then_with(|| right.document_frequency.cmp(&left.document_frequency))
                .then_with(|| left.text.cmp(&right.text))
        });
        let (best_distance, best) = *ranked.first()?;
        // Ambiguous candidates with identical evidence are suggestion-hostile. Keep raw search.
        if let Some((second_distance, second)) = ranked.get(1).copied()
            && best_distance == second_distance
            && best.privileged == second.privileged
            && best.document_frequency == second.document_frequency
        {
            return None;
        }
        Some(best)
    }
}

fn delete_variants(input: &str, max_distance: usize) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut frontier = vec![input.to_owned()];
    for _ in 0..max_distance {
        let mut next = Vec::new();
        for value in frontier {
            let chars = value.chars().collect::<Vec<_>>();
            for index in 0..chars.len() {
                let mut reduced = String::with_capacity(value.len());
                for (position, ch) in chars.iter().enumerate() {
                    if position != index {
                        reduced.push(*ch);
                    }
                }
                if seen.insert(reduced.clone()) {
                    next.push(reduced);
                }
            }
        }
        frontier = next;
    }
    seen
}

#[must_use]
pub fn damerau_levenshtein(left: &str, right: &str) -> usize {
    let a = left.chars().collect::<Vec<_>>();
    let b = right.chars().collect::<Vec<_>>();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut previous_previous = vec![0usize; b.len() + 1];
    let mut previous = (0..=b.len()).collect::<Vec<_>>();
    let mut current = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        for j in 1..=b.len() {
            let substitution = previous[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let deletion = previous[j] + 1;
            let insertion = current[j - 1] + 1;
            current[j] = substitution.min(deletion).min(insertion);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                current[j] = current[j].min(previous_previous[j - 2] + 1);
            }
        }
        std::mem::swap(&mut previous_previous, &mut previous);
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_transposition_costs_one() {
        assert_eq!(damerau_levenshtein("archtecture", "architecture"), 1);
        assert_eq!(damerau_levenshtein("ab", "ba"), 1);
    }

    #[test]
    fn snapshot_prefers_privileged_corpus_term() {
        let snapshot = CorrectionSnapshot::build(vec![
            CorrectionTerm {
                text: "architecture".into(),
                document_frequency: 2,
                privileged: true,
                typo_candidate: true,
            },
            CorrectionTerm {
                text: "architectures".into(),
                document_frequency: 20,
                privileged: false,
                typo_candidate: true,
            },
        ])
        .expect("snapshot");
        assert_eq!(
            snapshot
                .best_candidate("architecure", 2)
                .map(|term| term.text.as_str()),
            Some("architecture")
        );
    }

    #[test]
    fn typo_budget_overflow_keeps_exact_evidence_for_layout_fallback() {
        let snapshot = CorrectionSnapshot::build_with_limits(
            vec![CorrectionTerm {
                text: "перевод".into(),
                document_frequency: 8,
                privileged: true,
                typo_candidate: true,
            }],
            0,
            0,
        )
        .expect("layout-only snapshot");
        assert!(snapshot.evidence("перевод").is_some());
        // The delete index is built by the first typo query, so the budget is only *spent* there. That
        // is the point of the lazy build (ADR-0235): a session that never asks a typo question never
        // pays for the table, and this snapshot is the case where paying would have disabled typos.
        assert!(!snapshot.stats().deletes_built);
        assert!(snapshot.stats().typo_enabled);
        assert!(snapshot.best_candidate("переводд", 1).is_none());
        let after = snapshot.stats();
        assert!(after.deletes_built);
        assert!(!after.typo_enabled);
        assert_eq!(after.delete_keys, 0);
    }

    /// The exact-evidence lookup is a binary search over the one sorted copy of the terms; a term that
    /// sorts between two others, the first term and the last term must all still be found.
    #[test]
    fn evidence_is_found_by_binary_search_over_the_sorted_terms() {
        let term = |text: &str| CorrectionTerm {
            text: text.into(),
            document_frequency: 2,
            privileged: false,
            typo_candidate: true,
        };
        let snapshot = CorrectionSnapshot::build(vec![term("zeta"), term("alpha"), term("middle")])
            .expect("snapshot");
        for text in ["alpha", "middle", "zeta"] {
            assert_eq!(
                snapshot.evidence(text).map(|term| term.text.as_str()),
                Some(text),
                "{text} must be found"
            );
        }
        assert!(snapshot.evidence("alphabet").is_none());
        assert!(snapshot.evidence("aardvark").is_none());
        assert!(snapshot.evidence("zzz").is_none());
        // Case is the key, not the stored spelling: the corpus is lowercased when it is built.
        assert!(snapshot.evidence("ZETA").is_some());
    }
    #[test]
    fn evidence_only_term_never_becomes_a_typo_candidate() {
        let snapshot = CorrectionSnapshot::build(vec![CorrectionTerm {
            text: "порт".into(),
            document_frequency: 1,
            privileged: false,
            typo_candidate: false,
        }])
        .expect("evidence-only snapshot");
        assert!(snapshot.evidence("порт").is_some());
        assert!(snapshot.best_candidate("порь", 1).is_none());
    }
}
