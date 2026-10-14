//! `cargo run -p inkvault-core --example spelling_eval -- [--sweep] [--calibrate]`
//!
//! Runs the engine over `fixtures/spelling-eval/` and prints the metrics of handbook §16.2. With
//! `--sweep` it repeats the run for every threshold from 650 to 900 in steps of 25, which is what
//! `just spelling-calibrate` uses to pick `AUTOCORRECT_CONFIDENCE_MIN_PERMILLE` (§16.5).
//!
//! The harness is included by path so this example and `tests/spelling_eval_gate.rs` measure exactly
//! the same thing.

#[path = "../src/spelling/eval_harness.rs"]
mod harness;

use harness::{Fixture, Metrics, dictionary_summary, evaluate, label, slices};
use inkvault_core::spelling::policy;

/// The sweep's range, verbatim from handbook §16.5 step 2.
const SWEEP_FROM: u16 = 650;
const SWEEP_TO: u16 = 900;
const SWEEP_STEP: u16 = 25;

fn main() {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let sweep = arguments.iter().any(|value| value == "--sweep");
    let path = Fixture::repository_path();
    let fixture =
        Fixture::load(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));

    println!("fixture     {}", path.display());
    println!("windows     {}", fixture.windows.len());
    println!(
        "frequencies ru {} / en {}",
        fixture.frequencies["ru"].len(),
        fixture.frequencies["en"].len()
    );
    println!("dictionaries {}", dictionary_summary());
    println!(
        "threshold   {}",
        policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE
    );
    println!();

    let threshold = policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE;
    for (lang, class, split) in slices() {
        let metrics = evaluate(&fixture, lang, class, split, threshold);
        if metrics.windows == 0 {
            continue;
        }
        print_row(&label(lang, class, split), &metrics);
    }

    if sweep {
        println!();
        println!("threshold sweep (handbook §16.5)");
        for split in ["dev", "holdout"] {
            println!();
            println!("{split}: the smallest T that passes G1-G4 is the one the protocol picks");
            println!(
                "{:>8}  {:>10}  {:>10}  {:>10}  {:>10}",
                "T", "clean fp", "precision", "typo1 rec", "layout pr"
            );
            for threshold in (SWEEP_FROM..=SWEEP_TO).step_by(SWEEP_STEP as usize) {
                let clean = combined(&fixture, "clean", split, threshold, |metrics| {
                    metrics.false_positive_rate()
                });
                let precision = combined(&fixture, "typo1", split, threshold, Metrics::precision);
                let recall = combined(&fixture, "typo1", split, threshold, Metrics::recall);
                let layout = combined(&fixture, "layout", split, threshold, Metrics::precision);
                println!(
                    "{threshold:>8}  {:>9.2}%  {:>9.1}%  {:>9.1}%  {:>9.1}%",
                    clean * 100.0,
                    precision * 100.0,
                    recall * 100.0,
                    layout * 100.0
                );
            }
        }
        println!();
        println!(
            "the shipped threshold is {} — see docs/experiments/spelling-calibration-2026-10-14.md \
             for why the sweep does not move it",
            policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE
        );
    }
}

fn print_row(title: &str, metrics: &Metrics) {
    println!(
        "{title:>22}  n {:>4}  shown {:>4}  prec {:>6.1}%  rec {:>6.1}%  fp {:>6.1}%",
        metrics.windows,
        metrics.shown,
        metrics.precision() * 100.0,
        metrics.recall() * 100.0,
        metrics.false_positive_rate() * 100.0
    );
}

/// Pool the two languages for one class, then reduce to the metric the sweep column shows.
fn combined(
    fixture: &Fixture,
    class: &str,
    split: &str,
    threshold: u16,
    pick: impl Fn(&Metrics) -> f64,
) -> f64 {
    let mut windows = 0usize;
    let mut shown = 0usize;
    let mut recalled = 0usize;
    let mut changes = 0usize;
    let mut correct = 0usize;
    for lang in ["ru", "en"] {
        let metrics = evaluate(fixture, lang, class, split, threshold);
        windows += metrics.windows;
        shown += metrics.shown;
        recalled += metrics.recalled;
        changes += metrics.changes;
        correct += metrics.correct_changes;
    }
    pick(&Metrics {
        windows,
        shown,
        recalled,
        changes,
        correct_changes: correct,
    })
}
