use crate::{
    correction::CorrectionSnapshot,
    model::{QueryInterpretation, QueryInterpretationKind},
    query,
};

// `QueryTokenClass` and `classify_token` moved to `core::spelling::layout` in iteration 72 (handbook
// decision D21): the editor's spelling engine needs the same token classifier the search box has
// always had, and `core` may not depend on `search-index`. They are re-exported here so this module's
// API — and `plan` below — are unchanged.
pub use inkvault_core::spelling::layout::{QueryTokenClass, classify_token};

#[derive(Clone, Debug)]
pub struct QueryPlan {
    pub interpretation: QueryInterpretation,
    pub typo_fallback_query: Option<String>,
}

pub fn plan(raw_query: &str, forced_raw: bool, snapshot: Option<&CorrectionSnapshot>) -> QueryPlan {
    let mut interpretation = QueryInterpretation {
        raw_query: raw_query.to_owned(),
        effective_query: raw_query.to_owned(),
        suggestion: None,
        kind: QueryInterpretationKind::Raw,
        forced_raw,
    };
    if forced_raw {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    }
    let Some(snapshot) = snapshot else {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    };

    let raw_tokens = query::terms(raw_query);
    if raw_tokens.is_empty() {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    }

    if let Some(remapped) = keyboard_layout_alternative(raw_query) {
        let raw_evidence = raw_tokens
            .iter()
            .filter(|token| snapshot.evidence(token).is_some())
            .count();
        let mapped_tokens = query::terms(&remapped);
        let mapped_evidence = mapped_tokens
            .iter()
            .filter(|token| snapshot.evidence(token).is_some())
            .count();
        if raw_evidence == 0 && !mapped_tokens.is_empty() && mapped_evidence == mapped_tokens.len()
        {
            interpretation.effective_query = remapped;
            interpretation.kind = QueryInterpretationKind::LayoutCorrection;
            return QueryPlan {
                interpretation,
                typo_fallback_query: None,
            };
        }
    }

    let eligible = raw_tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| {
            classify_token(token) == QueryTokenClass::NaturalWord
                && snapshot.evidence(token).is_none()
        })
        .collect::<Vec<_>>();
    let strong_other_tokens = raw_tokens
        .iter()
        .filter(|token| snapshot.evidence(token).is_some())
        .count();
    let candidate_index = if eligible.len() == 1
        && (raw_tokens.len() == 1 || strong_other_tokens + 1 == raw_tokens.len())
    {
        Some(eligible[0].0)
    } else {
        None
    };

    let Some(candidate_index) = candidate_index else {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    };
    let token = &raw_tokens[candidate_index];
    let length = token.chars().count();
    let max_distance = match length {
        0..=3 => 0,
        4..=5 => 1,
        _ => 2,
    };
    if max_distance == 0 {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    }
    let Some(candidate) = snapshot.best_candidate(token, max_distance) else {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    };
    if candidate.text.eq_ignore_ascii_case(token) {
        return QueryPlan {
            interpretation,
            typo_fallback_query: None,
        };
    }
    let mut corrected = raw_tokens;
    corrected[candidate_index] = candidate.text.clone();
    let corrected_query = corrected.join(" ");
    interpretation.suggestion = Some(corrected_query.clone());
    interpretation.kind = QueryInterpretationKind::TypoSuggestion;
    QueryPlan {
        interpretation,
        typo_fallback_query: Some(corrected_query),
    }
}

/// The keyboard-layout alternative for a whole **query** (handbook decision D21).
///
/// The physical key mapping itself now lives in `core::spelling::layout`; what stays here is the
/// query-shaped part: a query is split into terms first, and every term has to look like a natural
/// word before any of it is remapped. A query with a path, an identifier or a number in it is left
/// exactly as typed.
#[must_use]
pub fn keyboard_layout_alternative(input: &str) -> Option<String> {
    let tokens = query::terms(input);
    if tokens.is_empty()
        || tokens
            .iter()
            .any(|token| classify_token(token) != QueryTokenClass::NaturalWord)
    {
        return None;
    }
    inkvault_core::spelling::layout::map_keyboard_str(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_mapping_is_physical_and_reversible_for_common_text() {
        assert_eq!(
            keyboard_layout_alternative("gthtdjl").as_deref(),
            Some("перевод")
        );
        assert_eq!(
            keyboard_layout_alternative("руддщ").as_deref(),
            Some("hello")
        );
        assert_eq!(keyboard_layout_alternative("rust::Vec"), None);
    }

    #[test]
    fn technical_tokens_do_not_enter_typo_policy() {
        assert_eq!(classify_token("serde_json"), QueryTokenClass::CodeLike);
        assert_eq!(classify_token("src/lib.rs"), QueryTokenClass::PathLike);
        assert_eq!(classify_token("E0502"), QueryTokenClass::CodeLike);
        assert_eq!(classify_token("архитектура"), QueryTokenClass::NaturalWord);
    }

    #[test]
    fn corpus_evidence_drives_layout_and_typo_without_touching_raw_text() {
        use crate::correction::{CorrectionSnapshot, CorrectionTerm};

        let snapshot = CorrectionSnapshot::build(vec![
            CorrectionTerm {
                text: "перевод".into(),
                document_frequency: 8,
                privileged: true,
                typo_candidate: true,
            },
            CorrectionTerm {
                text: "architecture".into(),
                document_frequency: 5,
                privileged: true,
                typo_candidate: true,
            },
        ])
        .expect("snapshot");

        let layout = plan("gthtdjl", false, Some(&snapshot));
        assert_eq!(layout.interpretation.raw_query, "gthtdjl");
        assert_eq!(layout.interpretation.effective_query, "перевод");
        assert_eq!(
            layout.interpretation.kind,
            QueryInterpretationKind::LayoutCorrection
        );

        let typo = plan("archtecture", false, Some(&snapshot));
        assert_eq!(typo.interpretation.raw_query, "archtecture");
        assert_eq!(
            typo.interpretation.suggestion.as_deref(),
            Some("architecture")
        );
        assert_eq!(typo.typo_fallback_query.as_deref(), Some("architecture"));

        let forced = plan("archtecture", true, Some(&snapshot));
        assert_eq!(forced.interpretation.effective_query, "archtecture");
        assert!(forced.interpretation.suggestion.is_none());
        assert!(forced.typo_fallback_query.is_none());
    }
    #[test]
    fn rare_body_term_can_prove_keyboard_layout_without_becoming_typo_noise() {
        use crate::correction::{CorrectionSnapshot, CorrectionTerm};

        let snapshot = CorrectionSnapshot::build(vec![CorrectionTerm {
            text: "порт".into(),
            document_frequency: 1,
            privileged: false,
            typo_candidate: false,
        }])
        .expect("snapshot");
        let layout = plan("gjhn", false, Some(&snapshot));
        assert_eq!(layout.interpretation.effective_query, "порт");
        assert_eq!(
            layout.interpretation.kind,
            QueryInterpretationKind::LayoutCorrection
        );
        assert!(snapshot.best_candidate("порь", 1).is_none());
    }
}
