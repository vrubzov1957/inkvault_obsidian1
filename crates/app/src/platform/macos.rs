use std::{
    fs,
    ops::Range,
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

function suggestionsForWord(checker, word) {
    if (!word || word.length === 0) return [];
    const preferred = strings(checker.userPreferredLanguages);
    const available = strings(checker.availableLanguages);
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

// JXA bridges a missing `NSDictionary` entry as an ObjC `nil` placeholder that is truthy in
// JavaScript (`typeof value === 'function'`, `String(value) === '[id nil]'`). A plain truthiness
// test on `objectForKey` therefore cannot tell "the host set this variable" from "the key is
// absent", and the suggestions branch would swallow every whole-document request. Unwrap first and
// accept only a non-empty string.
function environmentString(env, name) {
    const value = ObjC.unwrap(env.objectForKey(name));
    if (value === null || value === undefined) return null;
    const text = String(value);
    return text.length > 0 ? text : null;
}

function run() {
    const env = $.NSProcessInfo.processInfo.environment;
    const rawWord = env.objectForKey('INKVAULT_SPELLCHECK_WORD');
    const word = rawWord ? ObjC.unwrap(rawWord) : null;
    if (word) {
        return JSON.stringify({ suggestions: suggestionsForWord($.NSSpellChecker.sharedSpellChecker, word) });
    }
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

    return JSON.stringify({ ranges: out, preferred: preferred, available: available, used: used });
}
"#;

/// Ask AppKit's `NSSpellChecker` for all misspelled ranges. AppKit reports `NSRange` locations in
/// UTF-16 units; conversion to InkVault source offsets happens in the background spellcheck worker.
/// The Objective-C bridge is hosted by macOS' JXA process so the Rust workspace can keep its
/// `unsafe_code = "forbid"` invariant and avoid adding a native FFI dependency for one platform hook.
pub fn spell_suggestions(word: &str) -> Result<Vec<String>, String> {
    if word.trim().is_empty() {
        return Ok(Vec::new());
    }
    let output = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", SPELLCHECK_SCRIPT])
        .env("INKVAULT_SPELLCHECK_WORD", word)
        .output()
        .map_err(|error| format!("could not launch macOS spell checker suggestions: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!(
                "macOS spell checker suggestions exited with {}",
                output.status
            )
        } else {
            format!("macOS spell checker suggestions failed: {stderr}")
        });
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| {
        format!("macOS spell checker suggestions returned non-UTF-8 output: {error}")
    })?;
    let encoded = serde_json::from_str::<serde_json::Value>(stdout.trim())
        .map_err(|error| format!("could not decode macOS spell suggestions: {error}"))?;
    let suggestions = encoded
        .get("suggestions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| {
            format!(
                "macOS spell checker returned no suggestions array (reply keys: {})",
                reply_keys(&encoded)
            )
        })?;
    Ok(suggestions
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_owned)
        .take(10)
        .collect())
}

/// Reply keys of a spell-check reply, used to make a mode mismatch diagnosable in logs instead of
/// silently degrading to "no suggestions" or "no ranges".
fn reply_keys(value: &serde_json::Value) -> String {
    value.as_object().map_or_else(
        || "<not an object>".to_owned(),
        |object| object.keys().cloned().collect::<Vec<_>>().join(", "),
    )
}

pub fn spellcheck_utf16_ranges(text: &str) -> Result<Vec<Range<usize>>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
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
    Ok(ranges
        .iter()
        .filter_map(|value| {
            let pair = value.as_array()?;
            let location = usize::try_from(pair.first()?.as_u64()?).ok()?;
            let length = usize::try_from(pair.get(1)?.as_u64()?).ok()?;
            (length > 0).then_some(location..location.saturating_add(length))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both spell-check modes share one JXA entry point and are selected through the process
    /// environment. JXA bridges a missing variable as a truthy ObjC `nil` placeholder, so a mode
    /// selection that tests truthiness instead of an unwrapped string makes the whole-document
    /// request answer with a `suggestions` reply: the editor then silently loses every misspelling
    /// underline while the worker only logs a warning. These tests drive the real system bridge so
    /// that regression fails the suite instead of shipping as a quiet runtime warning.
    #[test]
    fn system_spellcheck_answers_a_whole_document_request_with_ranges() {
        let source = "This is a smaple sentnce with a typo.";
        let ranges = spellcheck_utf16_ranges(source)
            .expect("a whole-document request must be answered with misspelling ranges");
        let words = ranges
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
    }

    #[test]
    fn system_spellcheck_answers_a_word_request_with_suggestions() {
        let suggestions = spell_suggestions("helo")
            .expect("a word request must be answered with a suggestions array");
        assert!(
            !suggestions.is_empty(),
            "the system dictionary should suggest corrections for 'helo'"
        );
        assert!(suggestions.iter().all(|value| !value.trim().is_empty()));
    }

    #[test]
    fn reply_keys_make_a_mode_mismatch_diagnosable() {
        let suggestions_reply = serde_json::json!({ "suggestions": [] });
        assert_eq!(reply_keys(&suggestions_reply), "suggestions");
        assert_eq!(reply_keys(&serde_json::json!([])), "<not an object>");
    }
}
