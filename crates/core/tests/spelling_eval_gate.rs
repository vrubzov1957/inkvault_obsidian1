//! G1–G4 as a test (handbook §16.4).
//!
//! The gates run here rather than in a script because §16.4 makes them part of `cargo test
//! --workspace`: a change to a weight or to the threshold has to make a test red, or the
//! calibration report is a document nobody is obliged to agree with. The thresholds below are the
//! handbook's starting values and are only ever changed in the same commit as a calibration report.
//!
//! The harness is included by path, so this file and `examples/spelling_eval.rs` measure exactly the
//! same thing and the shipped binary contains neither.

#[path = "../src/spelling/eval_harness.rs"]
mod harness;

use harness::{Fixture, Metrics, evaluate, label};
use inkvault_core::spelling::policy;

/// Gate G1: a clean window must almost never be offered a correction.
const G1_FALSE_POSITIVE_RATE: f64 = 0.010;
/// Gate G2: of the changes offered, this share must be the right word.
const G2_PRECISION_DEV: f64 = 0.80;
/// Gate G2 on the holdout split. Lower than dev on purpose: the holdout sample is small, so the
/// threshold is not fitted to it (handbook §16.3).
const G2_PRECISION_HOLDOUT: f64 = 0.75;
/// Gate G3: the lower bound on recall, not the target.
const G3_RECALL_DEV: f64 = 0.25;
/// Gate G4: the layout class is judged on precision, because a layout mistake has a known answer.
const G4_PRECISION_DEV: f64 = 0.80;

fn fixture() -> Fixture {
    let path = Fixture::repository_path();
    Fixture::load(&path).unwrap_or_else(|error| panic!("fixture at {}: {error}", path.display()))
}

fn measure(fixture: &Fixture, lang: &str, class: &str, split: &str) -> Metrics {
    evaluate(
        fixture,
        lang,
        class,
        split,
        policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE,
    )
}

fn report(title: &str, metrics: &Metrics) {
    println!(
        "{title:>28}  windows {:>4}  shown {:>4}  precision {:>6.1}%  recall {:>6.1}%  fp {:>6.1}%",
        metrics.windows,
        metrics.shown,
        metrics.precision() * 100.0,
        metrics.recall() * 100.0,
        metrics.false_positive_rate() * 100.0
    );
}

/// The fixture is the input to every gate, so it is checked before anything is measured: a fixture
/// that silently shrank would make every gate easier to pass.
#[test]
fn the_fixture_is_the_one_the_generator_produces() {
    let fixture = fixture();
    assert_eq!(
        fixture.windows.len(),
        500,
        "handbook §16.1 asks for at least 500"
    );
    let mut classes = std::collections::BTreeMap::new();
    for window in &fixture.windows {
        *classes
            .entry((window.lang.clone(), window.class.clone()))
            .or_insert(0usize) += 1;
    }
    for (key, expected) in [
        (("ru".to_owned(), "typo1".to_owned()), 100usize),
        (("en".to_owned(), "typo1".to_owned()), 100),
        (("ru".to_owned(), "typo2".to_owned()), 30),
        (("en".to_owned(), "typo2".to_owned()), 30),
        (("ru".to_owned(), "layout".to_owned()), 20),
        (("en".to_owned(), "layout".to_owned()), 20),
        (("ru".to_owned(), "clean".to_owned()), 100),
        (("en".to_owned(), "clean".to_owned()), 100),
    ] {
        assert_eq!(classes.get(&key), Some(&expected), "{key:?}");
    }
    let dev = fixture.windows.iter().filter(|w| w.split == "dev").count();
    let holdout = fixture
        .windows
        .iter()
        .filter(|w| w.split == "holdout")
        .count();
    assert_eq!(dev + holdout, fixture.windows.len());
    assert!(
        (holdout as f64 / fixture.windows.len() as f64 - 1.0 / 3.0).abs() < 0.05,
        "the split is stratified two-thirds dev: {dev} dev, {holdout} holdout"
    );
    assert!(
        fixture.frequencies["ru"].len() > 1000 && fixture.frequencies["en"].len() > 1000,
        "the frozen frequency tables are what makes the eval independent of a live index"
    );
}

/// Gate G1 (handbook §16.3): false positives on `clean` windows, on both splits and both languages.
#[test]
fn g1_false_positive_rate_on_clean_windows() {
    let fixture = fixture();
    let mut worst = 0.0f64;
    for lang in ["ru", "en"] {
        for split in ["dev", "holdout"] {
            let metrics = measure(&fixture, lang, "clean", split);
            report(&label(lang, "clean", split), &metrics);
            worst = worst.max(metrics.false_positive_rate());
        }
    }
    assert!(
        worst <= G1_FALSE_POSITIVE_RATE,
        "G1: the worst clean false-positive rate is {:.3}%, above {:.1}%",
        worst * 100.0,
        G1_FALSE_POSITIVE_RATE * 100.0
    );
}

/// Gate G2 (handbook §16.3): precision of the changes that were offered.
#[test]
fn g2_precision_on_dev_and_holdout() {
    let fixture = fixture();
    for (split, floor) in [("dev", G2_PRECISION_DEV), ("holdout", G2_PRECISION_HOLDOUT)] {
        let mut changes = 0usize;
        let mut correct = 0usize;
        for lang in ["ru", "en"] {
            for class in ["typo1", "typo2", "layout"] {
                let metrics = measure(&fixture, lang, class, split);
                report(&label(lang, class, split), &metrics);
                changes += metrics.changes;
                correct += metrics.correct_changes;
            }
        }
        let precision = if changes == 0 {
            0.0
        } else {
            correct as f64 / changes as f64
        };
        assert!(
            precision >= floor,
            "G2 on {split}: precision {:.1}% is below {:.0}% ({correct}/{changes})",
            precision * 100.0,
            floor * 100.0
        );
    }
}

/// Gate G3 (handbook §16.3): recall on `typo1`, a lower bound rather than a target.
#[test]
fn g3_recall_on_single_edit_typos() {
    let fixture = fixture();
    let mut windows = 0usize;
    let mut recalled = 0usize;
    for lang in ["ru", "en"] {
        let metrics = measure(&fixture, lang, "typo1", "dev");
        report(&label(lang, "typo1", "dev"), &metrics);
        windows += metrics.windows;
        recalled += metrics.recalled;
    }
    let recall = recalled as f64 / windows as f64;
    assert!(
        recall >= G3_RECALL_DEV,
        "G3: recall on typo1/dev is {:.1}%, below {:.0}% ({recalled}/{windows})",
        recall * 100.0,
        G3_RECALL_DEV * 100.0
    );
}

/// Gate G4 (handbook §16.3): the layout class is judged on precision.
#[test]
fn g4_precision_on_layout_typos() {
    let fixture = fixture();
    let mut changes = 0usize;
    let mut correct = 0usize;
    let mut windows = 0usize;
    let mut recalled = 0usize;
    for lang in ["ru", "en"] {
        let metrics = measure(&fixture, lang, "layout", "dev");
        report(&label(lang, "layout", "dev"), &metrics);
        changes += metrics.changes;
        correct += metrics.correct_changes;
        windows += metrics.windows;
        recalled += metrics.recalled;
    }
    let precision = if changes == 0 {
        0.0
    } else {
        correct as f64 / changes as f64
    };
    println!(
        "layout recall (report, no gate): {:.1}% ({recalled}/{windows})",
        recalled as f64 / windows as f64 * 100.0
    );
    assert!(
        precision >= G4_PRECISION_DEV,
        "G4: layout precision {:.1}% is below {:.0}% ({correct}/{changes})",
        precision * 100.0,
        G4_PRECISION_DEV * 100.0
    );
}

/// Gate G6 (handbook §16.3): the two-edit class is reported and not gated.
#[test]
fn g6_two_edit_typos_are_reported_without_a_gate() {
    let fixture = fixture();
    for lang in ["ru", "en"] {
        for split in ["dev", "holdout"] {
            report(
                &label(lang, "typo2", split),
                &measure(&fixture, lang, "typo2", split),
            );
        }
    }
}

/// A gate is only meaningful if the engine can be made to fail it.
///
/// Two things are checked, and both are about the *measurement* rather than about the engine's
/// quality. First, the engine is alive: a `propose` that returned `None` everywhere would turn G1
/// green while measuring nothing, and every other gate would report a clean zero. Second, the
/// threshold is doing work: driving the same fixture at a threshold of zero has to offer strictly
/// more changes, or `AUTOCORRECT_CONFIDENCE_MIN_PERMILLE` is decoration.
///
/// The comparison deliberately runs on `typo1` rather than on `clean`. On `clean` the shipped
/// threshold offers nothing at all — which is the *point* of G1 — so the two runs would be equal and
/// the check would pass for the wrong reason. That the clean slice cannot demonstrate anything at
/// the shipped threshold is itself the honest finding, and it is reported in the calibration note.
#[test]
fn the_gates_can_actually_fail() {
    let fixture = fixture();
    for lang in ["ru", "en"] {
        let strict = measure(&fixture, lang, "typo1", "dev");
        assert!(
            strict.shown > 0,
            "{lang}/typo1/dev offered nothing at all; every gate above is measuring an empty set"
        );
        let permissive = evaluate(&fixture, lang, "typo1", "dev", 0);
        assert!(
            permissive.changes > strict.changes,
            "{lang}: a threshold of zero offered no more changes than {} does \
             (strict {:?} vs permissive {:?})",
            policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE,
            strict,
            permissive
        );
        assert!(
            permissive.precision() <= strict.precision(),
            "{lang}: relaxing the threshold raised precision, which means the sweep is not \
             measuring what it claims (strict {:?} vs permissive {:?})",
            strict,
            permissive
        );
    }
}
