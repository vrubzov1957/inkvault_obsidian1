use std::collections::{HashMap, HashSet};

const MAX_DELETE_DISTANCE: usize = 2;
/// Safety cap, not a product SLO. Crossing it disables typo correction and leaves raw/layout
/// search available. Real budgets are selected from the iteration benchmark data.
const MAX_DELETE_KEYS: usize = 750_000;
const MAX_POSTINGS: usize = 2_000_000;

#[derive(Clone, Debug, Default)]
pub struct CorrectionBuildStats {
    pub terms: usize,
    pub delete_keys: usize,
    pub postings: usize,
    /// False means corpus/layout evidence is still usable but typo candidates are disabled.
    pub typo_enabled: bool,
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

#[derive(Clone, Debug, Default)]
pub struct CorrectionSnapshot {
    terms: Vec<CorrectionTerm>,
    exact: HashMap<String, usize>,
    deletes: HashMap<String, Vec<usize>>,
    stats: CorrectionBuildStats,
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
        let exact = terms
            .iter()
            .enumerate()
            .map(|(index, term)| (term.text.clone(), index))
            .collect::<HashMap<_, _>>();
        let mut deletes: HashMap<String, Vec<usize>> = HashMap::new();
        let mut postings = 0usize;
        let mut typo_enabled = true;
        'terms: for (index, term) in terms.iter().enumerate() {
            if !term.typo_candidate {
                continue;
            }
            for deleted in delete_variants(&term.text, MAX_DELETE_DISTANCE) {
                if deletes.len() >= max_delete_keys && !deletes.contains_key(&deleted) {
                    typo_enabled = false;
                    break 'terms;
                }
                let list = deletes.entry(deleted).or_default();
                if list.last().copied() != Some(index) {
                    list.push(index);
                    postings += 1;
                    if postings > max_postings {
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
            deletes.clear();
            postings = 0;
        }
        let stats = CorrectionBuildStats {
            terms: terms.len(),
            delete_keys: deletes.len(),
            postings,
            typo_enabled,
        };
        Ok(Self {
            terms,
            exact,
            deletes,
            stats,
        })
    }

    #[must_use]
    pub fn stats(&self) -> &CorrectionBuildStats {
        &self.stats
    }

    #[must_use]
    pub fn evidence(&self, token: &str) -> Option<&CorrectionTerm> {
        self.exact
            .get(&token.to_lowercase())
            .and_then(|index| self.terms.get(*index))
    }

    #[must_use]
    pub fn best_candidate(&self, token: &str, max_distance: usize) -> Option<&CorrectionTerm> {
        if !self.stats.typo_enabled {
            return None;
        }
        let token = token.to_lowercase();
        let mut candidates = HashSet::<usize>::new();
        if let Some(index) = self.exact.get(&token) {
            candidates.insert(*index);
        }
        // A missing-character typo can itself be one of a dictionary term's delete keys
        // (`architecture` -> `archtecture`), so probe the raw token before generating its own
        // deletes. Conversely, an extra-character typo may reduce directly to an exact term.
        if let Some(indices) = self.deletes.get(&token) {
            candidates.extend(indices.iter().copied());
        }
        for deleted in delete_variants(&token, max_distance.min(MAX_DELETE_DISTANCE)) {
            if let Some(index) = self.exact.get(&deleted) {
                candidates.insert(*index);
            }
            if let Some(indices) = self.deletes.get(&deleted) {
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
        assert!(!snapshot.stats().typo_enabled);
        assert!(snapshot.best_candidate("переводд", 1).is_none());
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
