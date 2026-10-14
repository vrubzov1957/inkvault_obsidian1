//! The confidence formula (handbook §7.5) and its frequency table.
//!
//! Integer arithmetic throughout: the scale is permille, `0..=1000`, and no floating point value is
//! ever part of a decision. The frequency table is written out as integers and a test regenerates it
//! from `F(k) = round(250 · log₂(1 + k))`, so the table and the formula cannot drift.

use super::cache::EditKind;
use super::policy::{
    EDIT_POINTS_OTHER, EDIT_POINTS_STRUCTURAL, WEIGHT_EDIT, WEIGHT_FREQUENCY, WEIGHT_UNIQUE,
};

/// How many accepted candidates survived. `n = 1` is certainty, `n = 2` is a coin toss the formula
/// can still resolve with enough vault evidence, and anything above that is not guessed at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ambiguity {
    /// Exactly one candidate: `U = 1000`.
    Unique,
    /// Exactly two candidates: `U = 500`.
    Pair,
}

impl Ambiguity {
    /// The `U` component in permille.
    #[must_use]
    pub fn points(self) -> u32 {
        match self {
            Ambiguity::Unique => 1000,
            Ambiguity::Pair => 500,
        }
    }

    /// Classify a candidate count, or `None` when the count means "do not suggest" (handbook §7.5:
    /// `n = 0` and `n ≥ 3` both yield no proposal).
    #[must_use]
    pub fn from_candidate_count(count: usize) -> Option<Self> {
        match count {
            1 => Some(Ambiguity::Unique),
            2 => Some(Ambiguity::Pair),
            _ => None,
        }
    }
}

/// `F(k) = round(250 · log₂(1 + k))`, capped at 1000, for `k = 0..=15`.
///
/// Written out rather than computed because the decision path may not use floating point. The test
/// `the_frequency_table_is_the_formula` rebuilds every entry from the formula.
const FREQUENCY_POINTS: [u32; 16] = [
    0, 250, 396, 500, 580, 646, 702, 750, 792, 830, 865, 896, 925, 952, 977, 1000,
];

/// The vault-frequency component: `FREQUENCY_POINTS[min(df, 15)]`.
#[must_use]
pub fn frequency_points(df: u32) -> u32 {
    let index = (df as usize).min(FREQUENCY_POINTS.len() - 1);
    FREQUENCY_POINTS[index]
}

/// The whole formula: `(450·U + 300·F + 250·E) / 1000`, integer division (handbook §7.5).
#[must_use]
pub fn score_permille(ambiguity: Ambiguity, df: u32, edit: EditKind) -> u16 {
    let edit_points = match edit {
        EditKind::Structural => EDIT_POINTS_STRUCTURAL,
        EditKind::Other => EDIT_POINTS_OTHER,
    };
    let numerator = WEIGHT_UNIQUE * ambiguity.points()
        + WEIGHT_FREQUENCY * frequency_points(df)
        + WEIGHT_EDIT * edit_points;
    (numerator / 1000) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spelling::policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE;

    #[test]
    fn the_frequency_table_is_the_formula() {
        for (k, recorded) in FREQUENCY_POINTS.iter().enumerate() {
            let expected = (250.0 * (1.0 + k as f64).log2()).round() as u32;
            assert_eq!(
                *recorded,
                expected.min(1000),
                "FREQUENCY_POINTS[{k}] must be round(250·log2(1+{k})) capped at 1000"
            );
        }
        assert_eq!(FREQUENCY_POINTS[15], 1000, "k = 15 is the cap");
    }

    #[test]
    fn the_appendix_examples_hold() {
        // Handbook appendix B, rows 1, 2, 4 and 5.
        assert_eq!(score_permille(Ambiguity::Unique, 20, EditKind::Other), 900);
        assert_eq!(score_permille(Ambiguity::Unique, 4, EditKind::Other), 774);
        assert_eq!(
            score_permille(Ambiguity::Unique, 6, EditKind::Structural),
            910
        );
        assert_eq!(
            score_permille(Ambiguity::Unique, 0, EditKind::Structural),
            700
        );
        // Row 6: a pair resolved by strong evidence on the structural candidate.
        assert_eq!(
            score_permille(Ambiguity::Pair, 15, EditKind::Structural),
            775
        );
        // Row 6a: the same pair where the strong candidate is an ordinary edit falls short.
        assert_eq!(score_permille(Ambiguity::Pair, 15, EditKind::Other), 675);
        // Row 1a / 2a: without vault evidence nothing reaches the threshold.
        assert_eq!(score_permille(Ambiguity::Unique, 0, EditKind::Other), 600);
        assert_eq!(score_permille(Ambiguity::Unique, 2, EditKind::Other), 718);
    }

    #[test]
    fn score_is_monotone_in_frequency() {
        for ambiguity in [Ambiguity::Unique, Ambiguity::Pair] {
            for edit in [EditKind::Other, EditKind::Structural] {
                let mut previous = 0;
                for df in 0..40 {
                    let score = score_permille(ambiguity, df, edit);
                    assert!(
                        score >= previous,
                        "score must not fall as df rises ({ambiguity:?}, {edit:?}, df={df})"
                    );
                    previous = score;
                }
            }
        }
    }

    #[test]
    fn no_frequency_evidence_ever_reaches_the_threshold() {
        for ambiguity in [Ambiguity::Unique, Ambiguity::Pair] {
            for edit in [EditKind::Other, EditKind::Structural] {
                assert!(
                    score_permille(ambiguity, 0, edit) < AUTOCORRECT_CONFIDENCE_MIN_PERMILLE,
                    "decision D6: F = 0 must never be enough to show a suggestion"
                );
            }
        }
    }

    #[test]
    fn the_score_never_leaves_the_scale() {
        assert_eq!(
            score_permille(Ambiguity::Unique, 1000, EditKind::Structural),
            1000
        );
        assert_eq!(score_permille(Ambiguity::Pair, 0, EditKind::Other), 375);
    }

    #[test]
    fn only_one_or_two_candidates_can_be_scored() {
        assert_eq!(Ambiguity::from_candidate_count(0), None);
        assert_eq!(Ambiguity::from_candidate_count(1), Some(Ambiguity::Unique));
        assert_eq!(Ambiguity::from_candidate_count(2), Some(Ambiguity::Pair));
        assert_eq!(Ambiguity::from_candidate_count(3), None);
    }
}
