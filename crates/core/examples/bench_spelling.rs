//! `cargo run -p inkvault-core --release --example bench_spelling -- [--json]`
//!
//! The three measurements handbook §17 budgets, in one place:
//!
//! * **cold dictionary load** — ≤ 250 ms, in the worker thread, never on the UI thread;
//! * **`propose` on a window** — p95 ≤ 5 ms on a reference Mac, ≤ 20 ms on one vCPU (gate G7);
//! * **the whole-document pass** — ≤ 100 ms for a 5 MB note with the token cache warm, which is the
//!   Linux highlight's budget (handbook §7.8).
//!
//! Dictionary memory (gate G8, ≤ 25 MB) is deliberately **not** measured here. Reading a process's
//! resident set on macOS needs `task_info` and therefore `unsafe`, which this workspace denies; the
//! honest answer is to say so and name the command that does measure it, rather than to print a
//! number from a different quantity. See `--help` output below.
//!
//! Run it in `--release`: a debug build measures the absence of optimisation, not the engine.

use inkvault_core::{
    SourceOffset,
    spelling::{
        SpellingInput, TokenCache, UserDictionary, VaultFrequency, dictionaries, propose,
        scan_document, scan_tokens, status,
    },
};
use std::time::{Duration, Instant};

/// The vault stand-in for the benchmark: every candidate the fixture's corrections could need, with
/// a frequency high enough that the score clears the threshold.
struct FlatFrequencies;

impl VaultFrequency for FlatFrequencies {
    fn document_frequency(&self, vocab_key: &str) -> u32 {
        // One is enough for a single candidate to clear the threshold; the benchmark is about the
        // engine's cost, not about which words a vault happens to contain.
        u32::from(!vocab_key.is_empty())
    }
}

/// The window contexts the benchmark judges, taken verbatim from the handbook's own examples plus
/// the shapes that make the engine work hardest.
const CONTEXTS: &[&str] = &[
    "Я использую json тчерез ",
    "Он долджны прийти ",
    "recieve ",
    "Through the quick brown fox ",
    "The quick brown fox jumps over the lazy dog and then ",
    "скролл ",
    "модль ",
    "подобый ",
    "ghbdtn ",
    "руддщ ",
];

fn main() {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    if arguments.iter().any(|value| value == "--help") {
        println!(
            "usage: bench_spelling [--json]\n\n\
             Measures the three budgets of handbook §17: cold dictionary load, `propose` on a window\n\
             (p50/p95/p99 over {} contexts x 200 rounds), and a whole-document pass over a 5 MB note.\n\
             Run it in --release. Dictionary RSS is measured with `/usr/bin/time -l` (macOS).",
            CONTEXTS.len()
        );
        return;
    }
    let as_json = arguments.iter().any(|value| value == "--json");

    // 1. Cold load. The `OnceLock` makes this a one-shot, so the time is measured before anything
    //    else touches the dictionaries.
    let started = Instant::now();
    let loaded = dictionaries();
    let load = started.elapsed();
    let dicts = match loaded {
        Ok(dicts) => dicts,
        Err(error) => {
            eprintln!("dictionaries unavailable: {error}");
            std::process::exit(1);
        }
    };

    // 2. `propose` on a window. Each context is judged many times with a cold cache, because a warm
    //    cache measures the cache: the engine's own budget is for the first look at a word.
    let frequencies = FlatFrequencies;
    let user = UserDictionary::new();
    let mut samples: Vec<Duration> = Vec::new();
    for _ in 0..200 {
        for context in CONTEXTS {
            let mut cache = TokenCache::new();
            let input = SpellingInput {
                context,
                context_base: SourceOffset(0),
                excluded: &[],
            };
            let started = Instant::now();
            let _ = propose(
                &input,
                dicts,
                &mut cache,
                &user,
                &frequencies,
                &inkvault_core::spelling::Abbreviations::new(),
            );
            samples.push(started.elapsed());
        }
    }
    samples.sort_unstable();

    // 3. The whole-document pass, on a document built to be about five megabytes of prose.
    let document = synthetic_document(5 * 1024 * 1024);
    let mut cache = TokenCache::new();
    let started = Instant::now();
    let scan = scan_document(&document, &[], dicts, &mut cache, &user, Some(&frequencies));
    let scan_time = started.elapsed();

    let p50 = percentile(&samples, 0.50);
    let p95 = percentile(&samples, 0.95);
    let p99 = percentile(&samples, 0.99);

    if as_json {
        println!(
            "{{\n  \"dictionary_load_ms\": {:.1},\n  \"dictionary_status\": \"{}\",\n  \
             \"propose_p50_ms\": {:.3},\n  \"propose_p95_ms\": {:.3},\n  \"propose_p99_ms\": {:.3},\n  \
             \"propose_samples\": {},\n  \"scan_5mb_ms\": {:.1},\n  \"scan_tokens\": {},\n  \
             \"scan_misspelled\": {}\n}}",
            millis(load),
            status_label(),
            millis(p50),
            millis(p95),
            millis(p99),
            samples.len(),
            millis(scan_time),
            count_tokens(&document),
            scan.misspelled.len(),
        );
        return;
    }

    println!("dictionaries   {:.1} ms ({})", millis(load), status_label());
    println!(
        "propose        p50 {:.3} ms   p95 {:.3} ms   p99 {:.3} ms   ({} samples)",
        millis(p50),
        millis(p95),
        millis(p99),
        samples.len()
    );
    println!(
        "scan 5 MB      {:.1} ms   ({} tokens, {} flagged)",
        millis(scan_time),
        count_tokens(&document),
        scan.misspelled.len()
    );
    println!();
    println!(
        "budgets (handbook §17): load <= 250 ms, propose p95 <= 5 ms reference Mac / <= 20 ms 1 vCPU,"
    );
    println!("scan of a 5 MB note <= 100 ms. RSS (<= 25 MB, gate G8) is measured externally:");
    println!("  /usr/bin/time -l cargo run -p inkvault-core --release --example bench_spelling");
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn percentile(sorted: &[Duration], fraction: f64) -> Duration {
    if sorted.is_empty() {
        return Duration::ZERO;
    }
    let index = ((sorted.len() as f64 - 1.0) * fraction).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn status_label() -> String {
    match status() {
        inkvault_core::spelling::DictionaryStatus::Ready { fingerprint } => {
            format!("ready, {}", &fingerprint[..16])
        }
        inkvault_core::spelling::DictionaryStatus::Loading => "loading".to_owned(),
        inkvault_core::spelling::DictionaryStatus::Failed(error) => format!("failed: {error}"),
    }
}

fn count_tokens(text: &str) -> usize {
    scan_tokens(text).len()
}

/// A document of about `bytes` bytes of ordinary prose in both scripts.
///
/// Deliberately made of *real* words: the pass is bounded by the token cache, and a document of
/// gibberish would be all unique words and measure the cache's worst case rather than the budget's.
fn synthetic_document(bytes: usize) -> String {
    const SENTENCES: &[&str] = &[
        "The editor keeps the reader's place while the note is edited underneath them. ",
        "A suggestion is only offered when the vault itself contains the word it corrects to. ",
        "Редактор сохраняет место читателя, пока заметка меняется под ним. ",
        "Подсказка предлагается только тогда, когда само хранилище содержит исправленное слово. ",
        "Every queue in the subsystem is bounded, and a full queue drops the newest command. ",
        "Каждая очередь подсистемы ограничена, и заполненная очередь отбрасывает новейшую команду. ",
    ];
    let mut out = String::with_capacity(bytes + 256);
    let mut index = 0usize;
    while out.len() < bytes {
        out.push_str(SENTENCES[index % SENTENCES.len()]);
        if index % 4 == 3 {
            out.push('\n');
        }
        index += 1;
    }
    out
}
