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

function run() {
    const env = $.NSProcessInfo.processInfo.environment;
    const path = ObjC.unwrap(env.objectForKey('INKVAULT_SPELLCHECK_PATH'));
    const text = $.NSString.stringWithContentsOfFileEncodingError($(path), $.NSUTF8StringEncoding, null);
    if (!text) throw new Error('could not read spell-check input');
    const checker = $.NSSpellChecker.sharedSpellChecker;
    const out = [];
    const textLength = Number(text.length);
    let start = 0;
    while (start < textLength && out.length < 2048) {
        const range = checker.checkSpellingOfStringStartingAtLanguageWrapInSpellDocumentWithTagWordCount(
            text, start, null, false, 0, null
        );
        const location = Number(range.location);
        const length = Number(range.length);
        if (!Number.isFinite(location) || !Number.isFinite(length) || location < start || location >= textLength || length <= 0) {
            break;
        }
        out.push([location, length]);
        start = location + Math.max(length, 1);
    }
    return JSON.stringify(out);
}
"#;

/// Ask AppKit's `NSSpellChecker` for all misspelled ranges. AppKit reports `NSRange` locations in
/// UTF-16 units; conversion to InkVault source offsets happens in the background spellcheck worker.
/// The Objective-C bridge is hosted by macOS' JXA process so the Rust workspace can keep its
/// `unsafe_code = "forbid"` invariant and avoid adding a native FFI dependency for one platform hook.
pub fn spellcheck_utf16_ranges(text: &str) -> Result<Vec<Range<usize>>, String> {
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
    let encoded = serde_json::from_str::<Vec<[usize; 2]>>(stdout.trim())
        .map_err(|error| format!("could not decode macOS spell-check ranges: {error}"))?;
    Ok(encoded
        .into_iter()
        .filter_map(|[location, length]| {
            (length > 0).then_some(location..location.saturating_add(length))
        })
        .collect())
}
