use crate::spellcheck::SpellcheckScan;
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static SPELLCHECK_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

const SPELLCHECK_SCRIPT: &str = r#"
ObjC.import('AppKit');
ObjC.import('Foundation');

function strings(value) {
    const unwrapped = ObjC.deepUnwrap(value);
    if (!Array.isArray(unwrapped)) return [];
    return unwrapped.map(function (item) { return String(item); });
}

function primaryLanguage(tag) {
    return String(tag || '').toLowerCase().split(/[-_]/)[0];
}

function isCyrillicLanguage(tag) {
    const primary = primaryLanguage(tag);
    return ['ru', 'uk', 'be', 'bg', 'mk', 'sr', 'kk', 'ky', 'tt', 'mn'].indexOf(primary) >= 0;
}

function scriptForCodeUnit(code) {
    if ((code >= 0x0400 && code <= 0x052f) ||
        (code >= 0x2de0 && code <= 0x2dff) ||
        (code >= 0xa640 && code <= 0xa69f)) return 'cyrillic';
    if ((code >= 0x0041 && code <= 0x005a) ||
        (code >= 0x0061 && code <= 0x007a) ||
        (code >= 0x00c0 && code <= 0x024f) ||
        (code >= 0x1e00 && code <= 0x1eff)) return 'latin';
    return null;
}

function scriptRuns(text) {
    const out = [];
    let activeScript = null;
    let runStart = 0;
    for (let index = 0; index < text.length; index++) {
        const script = scriptForCodeUnit(text.charCodeAt(index));
        if (script === null) continue;
        if (activeScript === null) {
            activeScript = script;
            runStart = index;
        } else if (script !== activeScript) {
            out.push({ start: runStart, end: index, script: activeScript });
            activeScript = script;
            runStart = index;
        }
    }
    if (activeScript !== null) out.push({ start: runStart, end: text.length, script: activeScript });
    return out;
}

function languagesForScript(script, preferred, available) {
    function matches(language) {
        return script === 'cyrillic' ? isCyrillicLanguage(language) : !isCyrillicLanguage(language);
    }
    const preferredMatching = preferred.filter(matches);
    const source = preferredMatching.length > 0 ? preferredMatching : available.filter(matches);
    const out = [];
    for (const language of source) {
        if (out.indexOf(language) < 0) out.push(language);
    }
    return out;
}

function checkRun(checker, text, run, language) {
    if (!checker.setLanguage($(language))) return null;
    const segmentText = text.slice(run.start, run.end);
    if (segmentText.length === 0) return [];
    const segment = $(segmentText);
    const out = [];
    let start = 0;
    while (start < segmentText.length && out.length < 4096) {
        const range = checker.checkSpellingOfStringStartingAt(segment, start);
        const location = Number(range.location);
        const length = Number(range.length);
        if (!Number.isFinite(location) || !Number.isFinite(length) ||
            location < start || location >= segmentText.length || length <= 0) break;
        out.push([run.start + location, length]);
        start = location + Math.max(length, 1);
    }
    return out;
}

// The language lists are passed in rather than read here. `NSSpellChecker` answers both of them as
// `NSArray<NSString *>`, and bridging one to JavaScript means unwrapping every element: read per
// word, a document with ninety-six distinct typos unwrapped eighty strings ninety-six times for an
// answer that cannot have changed inside one pass.
function suggestionsForWord(checker, word, preferred, available) {
    if (!word || word.length === 0) return [];
    const script = scriptForCodeUnit(word.charCodeAt(0)) || 'latin';
    const languages = languagesForScript(script, preferred, available);
    const out = [];
    for (const language of languages) {
        const guesses = strings(
            checker.guessesForWordRangeInStringLanguageInSpellDocumentWithTag(
                $.NSMakeRange(0, word.length), $(word), $(language), 0
            )
        );
        for (const guess of guesses) {
            if (guess && out.indexOf(guess) < 0) out.push(guess);
            if (out.length >= 10) return out;
        }
    }
    return out;
}

// The corrections for the words this pass flagged, computed here rather than on demand later.
//
// The expensive part of asking AppKit for a correction is this process, not the lookup: the guess
// table is an in-memory dictionary. So a pass that already paid for the launch can answer "how many
// corrections does this word have" for every word it found, and the caller then knows the size of a
// correction list before it builds the menu that shows it -- which is what stops that menu from
// growing a row and taking it away again a moment later.
//
// Deduplicated by word, so a typo repeated twenty times costs one lookup. Bounded, so a document
// that is nothing but misspellings cannot turn one pass into an unbounded amount of dictionary work.
function documentSuggestions(checker, text, ranges, preferred, available) {
    const out = [];
    const seen = [];
    for (const pair of ranges) {
        if (out.length >= 96) break;
        const word = text.slice(pair[0], pair[0] + pair[1]);
        if (!word || word.length === 0) continue;
        if (seen.indexOf(word) >= 0) continue;
        seen.push(word);
        out.push([word, suggestionsForWord(checker, word, preferred, available)]);
    }
    return out;
}

// JXA bridges a missing `NSDictionary` entry as an ObjC `nil` placeholder that is truthy in
// JavaScript (`typeof value === 'function'`, `String(value) === '[id nil]'`). A plain truthiness
// test on `objectForKey` therefore cannot tell "the host set this variable" from "the key is
// absent".
function environmentString(env, name) {
    const value = ObjC.unwrap(env.objectForKey(name));
    if (value === null || value === undefined) return null;
    const text = String(value);
    return text.length > 0 ? text : null;
}

function run() {
    const env = $.NSProcessInfo.processInfo.environment;
    const path = environmentString(env, 'INKVAULT_SPELLCHECK_PATH');
    if (path === null) throw new Error('missing spell-check input');
    const nativeText = $.NSString.stringWithContentsOfFileEncodingError($(path), $.NSUTF8StringEncoding, null);
    if (!nativeText) throw new Error('could not read spell-check input');
    const text = ObjC.unwrap(nativeText);
    const checker = $.NSSpellChecker.sharedSpellChecker;
    const preferred = strings(checker.userPreferredLanguages);
    const available = strings(checker.availableLanguages);
    const out = [];
    const used = [];

    // AppKit's whole-document automatic language identification can settle on one dominant
    // language. InkVault keeps system dictionaries authoritative, partitions only at Unicode
    // script changes, and treats a token as misspelled only when every configured dictionary for
    // that script reports the same range. This supports mixed-language notes without bundling data.
    checker.automaticallyIdentifiesLanguages = false;
    for (const scriptRun of scriptRuns(text)) {
        if (out.length >= 2048) break;
        const languages = languagesForScript(scriptRun.script, preferred, available);
        let common = null;
        for (const language of languages) {
            const misses = checkRun(checker, text, scriptRun, language);
            if (misses === null) continue;
            if (used.indexOf(language) < 0) used.push(language);
            const keys = misses.map(function (pair) { return pair[0] + ':' + pair[1]; });
            if (common === null) {
                common = keys;
            } else {
                common = common.filter(function (key) { return keys.indexOf(key) >= 0; });
            }
            if (common.length === 0) break;
        }
        if (common !== null) {
            for (const key of common) {
                if (out.length >= 2048) break;
                const parts = key.split(':');
                out.push([Number(parts[0]), Number(parts[1])]);
            }
        }
    }

    return JSON.stringify({ ranges: out, preferred: preferred, available: available, used: used,
        suggestions: documentSuggestions(checker, text, out, preferred, available) });
}
"#;

/// Reply keys of a spell-check reply, used to make a mode mismatch diagnosable in logs instead of
/// silently degrading to "no ranges".
fn reply_keys(value: &serde_json::Value) -> String {
    value.as_object().map_or_else(
        || "<not an object>".to_owned(),
        |object| object.keys().cloned().collect::<Vec<_>>().join(", "),
    )
}

/// One whole-document spell-check pass through the system's own `NSSpellChecker`.
///
/// **Measured** (iteration 81, item 10, this machine, `osascript` timed directly against the script
/// below): a 34-character note costs ~0.10 s, a 14 KB mixed Russian/English note ~0.27 s, and the
/// worker's own debounce is 180 ms on top. The fixed ~0.10 s is the `osascript` launch and the JXA
/// compile of this script; the rest is the scan, which is whole-document and runs once per language of
/// each script run by design (the dictionaries have to agree before a token counts as misspelled).
///
/// So the report's "sometimes 1–2 s" is not a wrong API and not a missing debounce: it is a long note
/// paying the linear scan, roughly 0.2 s per 14 KB, plus 0.1 s of launch. What is *not* here is an
/// incremental path — the pass always starts at offset 0 — and that is the gap named in the iteration
/// report rather than papered over: fixing it means scanning only the changed window and rebasing the
/// ranges outside it, which is a design change with its own correctness traps.
///
/// **Iteration 84** measured the launch again, and it is worse than the 0.10 s above: `osascript -l
/// JavaScript -e …` costs **331 ms** on this machine before a single word is examined. That is the
/// floor every pass paid, which is why the incremental scan of iteration 82 could not be felt. The
/// pass now runs in this process through [`super::macos_spellcheck`] — same checker, same algorithm,
/// no launch — and the bridge below is kept only as the fallback for a system whose shared checker
/// refuses to answer.
///
/// The two things this function does do about the cost: it computes every flagged word's corrections
/// inside the same pass (the process is already paid for), and it reads the system's language lists
/// once per pass rather than once per word.
pub fn spellcheck_scan(text: &str) -> Result<SpellcheckScan, String> {
    if text.is_empty() {
        return Ok(SpellcheckScan::default());
    }
    // In-process first: one dictionary lookup instead of a 331 ms process launch. The bridge is not
    // dead code — it is the answer on a system where the shared checker has no dictionaries or the
    // bindings are missing a symbol — but it is the slow path, so it must not be the default.
    match super::macos_spellcheck::scan(text) {
        Ok(scan) => return Ok(scan),
        Err(error) => {
            tracing::warn!(
                target: "inkvault::spellcheck",
                %error,
                "in-process spell checker refused; falling back to the JXA bridge"
            );
        }
    }
    spellcheck_scan_via_bridge(text)
}

/// The pre-iteration-84 path: write the text to a temporary file and drive `NSSpellChecker` from a
/// fresh `osascript` process.
///
/// Kept because it is the only fallback when the in-process checker cannot answer, and because it is
/// what the measured numbers in the doc comment above were taken against. Nothing should call it
/// except [`spellcheck_scan`].
fn spellcheck_scan_via_bridge(text: &str) -> Result<SpellcheckScan, String> {
    if text.is_empty() {
        return Ok(SpellcheckScan::default());
    }
    let request_id = SPELLCHECK_REQUEST_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "inkvault-spellcheck-{}-{request_id}.txt",
        std::process::id()
    ));
    fs::write(&path, text)
        .map_err(|error| format!("could not prepare macOS spell-check input: {error}"))?;
    let output = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", SPELLCHECK_SCRIPT])
        .env("INKVAULT_SPELLCHECK_PATH", &path)
        .output();
    let _ = fs::remove_file(&path);
    let output =
        output.map_err(|error| format!("could not launch macOS spell checker: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("macOS spell checker exited with {}", output.status)
        } else {
            format!("macOS spell checker failed: {stderr}")
        });
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|error| format!("macOS spell checker returned non-UTF-8 output: {error}"))?;
    let encoded = serde_json::from_str::<serde_json::Value>(stdout.trim())
        .map_err(|error| format!("could not decode macOS spell-check ranges: {error}"))?;
    let preferred = encoded
        .get("preferred")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let available = encoded
        .get("available")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    let used = encoded
        .get("used")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    tracing::debug!(
        target: "inkvault::spellcheck",
        ?preferred,
        available,
        ?used,
        "macOS system spell-check languages"
    );
    let ranges = encoded
        .get("ranges")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| {
            format!(
                "macOS spell checker returned no ranges array (reply keys: {})",
                reply_keys(&encoded)
            )
        })?;
    let ranges = ranges
        .iter()
        .filter_map(|value| {
            let pair = value.as_array()?;
            let location = usize::try_from(pair.first()?.as_u64()?).ok()?;
            let length = usize::try_from(pair.get(1)?.as_u64()?).ok()?;
            (length > 0).then_some(location..location.saturating_add(length))
        })
        .collect::<Vec<_>>();
    // A missing `suggestions` key is not an error: an older bridge, or a document whose flagged
    // words had no corrections at all, both answer with ranges and no corrections. The menu treats a
    // word it has never heard of as "no corrections yet", so degrading to an empty list here is
    // safe — it costs one extra lookup later, not a wrong answer.
    let suggestions = encoded
        .get("suggestions")
        .and_then(serde_json::Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    let pair = entry.as_array()?;
                    let word = pair.first()?.as_str()?.to_owned();
                    let guesses = pair
                        .get(1)?
                        .as_array()?
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .take(10)
                        .collect::<Vec<_>>();
                    Some((word, guesses))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(SpellcheckScan {
        ranges,
        suggestions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both spell-check modes share one JXA entry point and are selected through the process
    /// environment. JXA bridges a missing variable as a truthy ObjC `nil` placeholder, so a mode
    /// selection that tests truthiness instead of an unwrapped string makes the whole-document
    /// request answer with a `suggestions` reply: the editor then silently loses every misspelling
    /// underline while the worker only logs a warning. These tests drive the real system checker —
    /// in process since iteration 84, through the bridge only if that refuses — so that regression
    /// fails the suite instead of shipping as a quiet runtime warning.
    /// See `macos_spellcheck`'s runner probe: a CI host with no working spell service flags nothing,
    /// which is an environment fact rather than a regression. Only `CI` is allowed to skip; a
    /// developer machine still fails on an empty scan.
    fn runner_has_no_spell_service(probe: &str) -> bool {
        if std::env::var_os("CI").is_none() {
            return false;
        }
        let empty = spellcheck_scan(probe).is_ok_and(|scan| scan.ranges.is_empty());
        if empty {
            eprintln!(
                "skipping: this CI host's system spell service flags no misspelling in {probe:?}"
            );
        }
        empty
    }

    #[test]
    fn system_spellcheck_answers_a_whole_document_request_with_ranges() {
        if runner_has_no_spell_service("smaple") {
            return;
        }
        let source = "This is a smaple sentnce with a typo.";
        // ASCII only on purpose: the ranges are UTF-16 units, which for this string are also bytes,
        // so the slice below is meaningful. A Cyrillic assertion would need the worker's conversion.
        let scan = spellcheck_scan(source)
            .expect("a whole-document request must be answered with misspelling ranges");
        let words = scan
            .ranges
            .iter()
            .map(|range| &source[range.start..range.end])
            .collect::<Vec<_>>();
        assert!(
            words.contains(&"smaple"),
            "expected the first misspelling in {words:?}"
        );
        assert!(
            words.contains(&"sentnce"),
            "expected the second misspelling in {words:?}"
        );
        // The same pass has to answer for the words it flagged, or the editor's context menu has no
        // way to size itself before it opens.
        let corrected = scan
            .suggestions
            .iter()
            .map(|(word, _)| word.as_str())
            .collect::<Vec<_>>();
        assert!(
            corrected.contains(&"smaple"),
            "expected a correction entry for the first misspelling in {corrected:?}"
        );
        assert!(
            corrected.contains(&"sentnce"),
            "expected a correction entry for the second misspelling in {corrected:?}"
        );
    }

    #[test]
    fn reply_keys_make_a_mode_mismatch_diagnosable() {
        let suggestions_reply = serde_json::json!({ "suggestions": [] });
        assert_eq!(reply_keys(&suggestions_reply), "suggestions");
        assert_eq!(reply_keys(&serde_json::json!([])), "<not an object>");
    }
}
