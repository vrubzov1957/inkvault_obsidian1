use crate::spellcheck::SpellcheckScan;
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static SPELLCHECK_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

/// The PowerShell bridge for both spell-check entry points, with the console window suppressed.
///
/// A document pass runs on every keystroke, and each run starts this process; without
/// `CREATE_NO_WINDOW` a GUI application starting a console program flashes a terminal window for as
/// long as the child lives, which is what made the editor blink on every keypress on Windows. The
/// flag lives here rather than at each call site because the two call sites are the only places that
/// start this bridge, and both are on paths a user can trigger accidentally.
fn spellcheck_command() -> Command {
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-Sta",
        "-Command",
        SPELLCHECK_SCRIPT,
    ]);
    crate::platform::hide_console_window(&mut command);
    command
}

// Windows' Spell Checking API is an IUnknown COM surface rather than Automation/IDispatch. Keep
// the Rust workspace free of unsafe FFI by hosting the small COM adapter in the system PowerShell
// process. The C# declarations mirror spellcheck.h; the worker remains off the GPUI thread.
const SPELLCHECK_SCRIPT: &str = r##"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
try {
    $env:INKVAULT_SPELLCHECK_LANGUAGES = ((Get-WinUserLanguageList | ForEach-Object { $_.LanguageTag }) -join ';')
} catch {
    $env:INKVAULT_SPELLCHECK_LANGUAGES = ''
}
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.InteropServices;

namespace InkVaultSpellcheck {
    [ComImport, Guid("00000101-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IEnumString {
        [PreserveSig] int Next(uint celt, [MarshalAs(UnmanagedType.LPWStr)] out string value, IntPtr fetched);
    }

    [ComImport, Guid("8E018A9D-2415-4677-BF08-794EA61F94BB"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISpellCheckerFactory {
        [PreserveSig] int get_SupportedLanguages(out IEnumString value);
        [PreserveSig] int IsSupported([MarshalAs(UnmanagedType.LPWStr)] string languageTag, [MarshalAs(UnmanagedType.Bool)] out bool value);
        [PreserveSig] int CreateSpellChecker([MarshalAs(UnmanagedType.LPWStr)] string languageTag, out ISpellChecker value);
    }

    [ComImport, Guid("B6FD0B71-E2BC-4653-8D05-F197E412770B"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISpellChecker {
        [PreserveSig] int get_LanguageTag(out IntPtr value);
        [PreserveSig] int Check([MarshalAs(UnmanagedType.LPWStr)] string text, out IEnumSpellingError value);
        [PreserveSig] int Suggest([MarshalAs(UnmanagedType.LPWStr)] string word, out IEnumString value);
    }

    [ComImport, Guid("803E3BD4-2828-4410-8290-418D1D73C762"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IEnumSpellingError {
        [PreserveSig] int Next(out ISpellingError value);
    }

    [ComImport, Guid("B7C82D61-FBE8-4B47-9B27-6C0D2E0DE0A3"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISpellingError {
        [PreserveSig] int get_StartIndex(out uint value);
        [PreserveSig] int get_Length(out uint value);
    }

    sealed class ScriptRun {
        public int Start;
        public int End;
        public bool Cyrillic;
    }

    public static class Bridge {
        static string PrimaryLanguage(string tag) {
            if (String.IsNullOrWhiteSpace(tag)) return String.Empty;
            int split = tag.IndexOfAny(new char[] {'-', '_'});
            return (split < 0 ? tag : tag.Substring(0, split)).ToLowerInvariant();
        }

        static bool IsCyrillicLanguage(string tag) {
            string primary = PrimaryLanguage(tag);
            switch (primary) {
                case "ru": case "uk": case "be": case "bg": case "mk": case "sr":
                case "kk": case "ky": case "tt": case "mn": return true;
                default: return false;
            }
        }

        static int ScriptOf(char ch) {
            int code = (int)ch;
            if ((code >= 0x0400 && code <= 0x052f) ||
                (code >= 0x2de0 && code <= 0x2dff) ||
                (code >= 0xa640 && code <= 0xa69f)) return 2;
            if ((code >= 0x0041 && code <= 0x005a) ||
                (code >= 0x0061 && code <= 0x007a) ||
                (code >= 0x00c0 && code <= 0x024f) ||
                (code >= 0x1e00 && code <= 0x1eff)) return 1;
            return 0;
        }

        static List<ScriptRun> Runs(string text) {
            var runs = new List<ScriptRun>();
            int active = 0;
            int start = 0;
            for (int index = 0; index < text.Length; index++) {
                int script = ScriptOf(text[index]);
                if (script == 0) continue;
                if (active == 0) {
                    active = script;
                    start = index;
                } else if (script != active) {
                    runs.Add(new ScriptRun { Start = start, End = index, Cyrillic = active == 2 });
                    active = script;
                    start = index;
                }
            }
            if (active != 0) runs.Add(new ScriptRun { Start = start, End = text.Length, Cyrillic = active == 2 });
            return runs;
        }

        static List<string> UserPreferredLanguages() {
            var outLanguages = new List<string>();
            string env = Environment.GetEnvironmentVariable("INKVAULT_SPELLCHECK_LANGUAGES") ?? String.Empty;
            foreach (string raw in env.Split(new char[] {';'}, StringSplitOptions.RemoveEmptyEntries)) {
                string language = raw.Trim();
                if (language.Length > 0 && !outLanguages.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); }))
                    outLanguages.Add(language);
            }
            string[] cultures = new string[] { CultureInfo.CurrentUICulture.Name, CultureInfo.CurrentCulture.Name };
            foreach (string language in cultures) {
                if (!String.IsNullOrWhiteSpace(language) && !outLanguages.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); }))
                    outLanguages.Add(language);
            }
            return outLanguages;
        }

        static List<string> SupportedLanguages(ISpellCheckerFactory factory) {
            var languages = new List<string>();
            IEnumString values = null;
            try {
                int hr = factory.get_SupportedLanguages(out values);
                if (hr != 0 || values == null) return languages;
                while (languages.Count < 256) {
                    string language;
                    hr = values.Next(1, out language, IntPtr.Zero);
                    if (hr != 0 || String.IsNullOrWhiteSpace(language)) break;
                    languages.Add(language);
                }
            } finally {
                if (values != null) Marshal.FinalReleaseComObject(values);
            }
            return languages;
        }

        static List<string> LanguagesForScript(bool cyrillic, List<string> preferred, List<string> supported) {
            var languages = new List<string>();
            foreach (string language in preferred) {
                if (supported.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); }) &&
                    IsCyrillicLanguage(language) == cyrillic &&
                    !languages.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); }))
                    languages.Add(language);
            }
            if (languages.Count > 0) return languages;
            foreach (string language in supported) {
                if (IsCyrillicLanguage(language) == cyrillic &&
                    !languages.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); }))
                    languages.Add(language);
            }
            return languages;
        }

        static ISpellChecker CheckerFor(ISpellCheckerFactory factory, string language, Dictionary<string, ISpellChecker> cache) {
            ISpellChecker checker;
            if (cache.TryGetValue(language, out checker)) return checker;
            bool supported;
            if (factory.IsSupported(language, out supported) != 0 || !supported) return null;
            if (factory.CreateSpellChecker(language, out checker) != 0 || checker == null) return null;
            cache.Add(language, checker);
            return checker;
        }

        static HashSet<string> CheckRun(ISpellChecker checker, string text, ScriptRun run) {
            string segment = text.Substring(run.Start, run.End - run.Start);
            var ranges = new HashSet<string>(StringComparer.Ordinal);
            IEnumSpellingError errors = null;
            try {
                int hr = checker.Check(segment, out errors);
                if (hr != 0) Marshal.ThrowExceptionForHR(hr);
                while (ranges.Count < 4096 && errors != null) {
                    ISpellingError error;
                    hr = errors.Next(out error);
                    if (hr != 0 || error == null) break;
                    try {
                        uint start, length;
                        if (error.get_StartIndex(out start) == 0 && error.get_Length(out length) == 0 && length > 0) {
                            ulong absolute = (ulong)run.Start + (ulong)start;
                            ranges.Add(absolute.ToString(CultureInfo.InvariantCulture) + ":" + length.ToString(CultureInfo.InvariantCulture));
                        }
                    } finally { Marshal.FinalReleaseComObject(error); }
                }
            } finally {
                if (errors != null) Marshal.FinalReleaseComObject(errors);
            }
            return ranges;
        }

        static List<string> SuggestionsForWord(ISpellCheckerFactory factory, Dictionary<string, ISpellChecker> checkers, List<string> preferred, List<string> supported, string word) {
            var suggestions = new List<string>();
            if (String.IsNullOrWhiteSpace(word)) return suggestions;
            bool cyrillic = ScriptOf(word[0]) == 2;
            List<string> languages = LanguagesForScript(cyrillic, preferred, supported);
            foreach (string language in languages) {
                ISpellChecker checker = CheckerFor(factory, language, checkers);
                if (checker == null) continue;
                IEnumString values = null;
                try {
                    int hr = checker.Suggest(word, out values);
                    if (hr != 0 || values == null) continue;
                    while (suggestions.Count < 10) {
                        string value;
                        hr = values.Next(1, out value, IntPtr.Zero);
                        if (hr != 0 || String.IsNullOrWhiteSpace(value)) break;
                        if (!suggestions.Exists(delegate(string item) { return String.Equals(item, value, StringComparison.Ordinal); }))
                            suggestions.Add(value);
                    }
                } finally {
                    if (values != null) Marshal.FinalReleaseComObject(values);
                }
                if (suggestions.Count >= 10) break;
            }
            return suggestions;
        }

        public static string SuggestWord(string word) {
            if (String.IsNullOrWhiteSpace(word)) return String.Empty;
            Type factoryType = Type.GetTypeFromCLSID(new Guid("7AB36653-1796-484B-BDFA-E74F1DB7C1DC"), true);
            object rawFactory = Activator.CreateInstance(factoryType);
            var factory = (ISpellCheckerFactory)rawFactory;
            var checkers = new Dictionary<string, ISpellChecker>(StringComparer.OrdinalIgnoreCase);
            try {
                List<string> preferred = UserPreferredLanguages();
                List<string> supported = SupportedLanguages(factory);
                return String.Join("\n", SuggestionsForWord(factory, checkers, preferred, supported, word).ToArray());
            } finally {
                foreach (ISpellChecker checker in checkers.Values) Marshal.FinalReleaseComObject(checker);
                if (rawFactory != null) Marshal.FinalReleaseComObject(rawFactory);
            }
        }

        public static string CheckFile(string path) {
            string text = System.IO.File.ReadAllText(path, System.Text.Encoding.UTF8);
            if (text.Length == 0) return String.Empty;
            Type factoryType = Type.GetTypeFromCLSID(new Guid("7AB36653-1796-484B-BDFA-E74F1DB7C1DC"), true);
            object rawFactory = Activator.CreateInstance(factoryType);
            var factory = (ISpellCheckerFactory)rawFactory;
            var checkers = new Dictionary<string, ISpellChecker>(StringComparer.OrdinalIgnoreCase);
            try {
                List<string> preferred = UserPreferredLanguages();
                List<string> supported = SupportedLanguages(factory);
                var used = new List<string>();
                var ranges = new List<string>();
                foreach (ScriptRun run in Runs(text)) {
                    if (ranges.Count >= 2048) break;
                    List<string> languages = LanguagesForScript(run.Cyrillic, preferred, supported);
                    HashSet<string> common = null;
                    foreach (string language in languages) {
                        ISpellChecker checker = CheckerFor(factory, language, checkers);
                        if (checker == null) continue;
                        if (!used.Exists(delegate(string item) { return String.Equals(item, language, StringComparison.OrdinalIgnoreCase); })) used.Add(language);
                        HashSet<string> misses = CheckRun(checker, text, run);
                        if (common == null) common = misses;
                        else common.IntersectWith(misses);
                        if (common.Count == 0) break;
                    }
                    if (common != null) {
                        foreach (string range in common) {
                            if (ranges.Count >= 2048) break;
                            ranges.Add(range);
                        }
                    }
                }
                var lines = new List<string>();
                lines.Add("#preferred=" + String.Join(";", preferred.ToArray()));
                lines.Add("#supported=" + String.Join(";", supported.ToArray()));
                lines.Add("#used=" + String.Join(";", used.ToArray()));
                lines.AddRange(ranges);
                // The corrections for the words just flagged, answered here rather than on demand
                // later. Asking for a correction costs a process launch, not a lookup, so a pass that
                // already has the checker open answers for every word it found -- which is what lets
                // the editor's right-click menu know how tall to be before it opens. Deduplicated by
                // word and bounded, so a document that is nothing but misspellings cannot turn one
                // pass into an unbounded amount of dictionary work.
                lines.Add("#suggestions");
                var seen = new List<string>();
                foreach (string range in ranges) {
                    if (seen.Count >= 96) break;
                    string[] parts = range.Split(':');
                    int start, length;
                    if (parts.Length != 2 ||
                        !Int32.TryParse(parts[0], NumberStyles.Integer, CultureInfo.InvariantCulture, out start) ||
                        !Int32.TryParse(parts[1], NumberStyles.Integer, CultureInfo.InvariantCulture, out length)) continue;
                    if (length <= 0 || start < 0 || start + length > text.Length) continue;
                    string word = text.Substring(start, length);
                    if (word.Length == 0 || seen.Contains(word)) continue;
                    seen.Add(word);
                    lines.Add(word + "\t" + String.Join("\t", SuggestionsForWord(factory, checkers, preferred, supported, word).ToArray()));
                }
                return String.Join("\n", lines.ToArray());
            } finally {
                foreach (ISpellChecker checker in checkers.Values) Marshal.FinalReleaseComObject(checker);
                if (rawFactory != null) Marshal.FinalReleaseComObject(rawFactory);
            }
        }
    }
}
'@
if ($env:INKVAULT_SPELLCHECK_WORD) {
    [InkVaultSpellcheck.Bridge]::SuggestWord($env:INKVAULT_SPELLCHECK_WORD)
} else {
    [InkVaultSpellcheck.Bridge]::CheckFile($env:INKVAULT_SPELLCHECK_PATH)
}
"##;

/// Ask Windows' system Spell Checking API for the corrections of one word. The API is available from
/// Windows 8 onward; the bridge hosts the COM surface in PowerShell so the Rust workspace stays free
/// of unsafe FFI.
pub fn spell_suggestions(word: &str) -> Result<Vec<String>, String> {
    if word.trim().is_empty() {
        return Ok(Vec::new());
    }
    let output = spellcheck_command()
        .env("INKVAULT_SPELLCHECK_WORD", word)
        .output()
        .map_err(|error| format!("could not launch Windows spell checker suggestions: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!(
                "Windows spell checker suggestions exited with {}",
                output.status
            )
        } else {
            format!("Windows spell checker suggestions failed: {stderr}")
        });
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| {
        format!("Windows spell checker suggestions returned non-UTF-8 output: {error}")
    })?;
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(10)
        .map(str::to_owned)
        .collect())
}

/// Ask Windows' system Spell Checking API for one whole-document pass: the misspelled ranges and the
/// corrections for the distinct words behind them.
///
/// The corrections arrive as an optional trailing section, so an older bridge — or a malformed line
/// inside it — costs the editor's context menu its size hint for a word rather than failing the pass
/// and losing every misspelling underline with it.
pub fn spellcheck_scan(text: &str) -> Result<SpellcheckScan, String> {
    if text.is_empty() {
        return Ok(SpellcheckScan::default());
    }
    let request_id = SPELLCHECK_REQUEST_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "inkvault-spellcheck-{}-{request_id}.txt",
        std::process::id()
    ));
    fs::write(&path, text)
        .map_err(|error| format!("could not prepare Windows spell-check input: {error}"))?;
    let output = spellcheck_command()
        .env("INKVAULT_SPELLCHECK_PATH", &path)
        .output();
    let _ = fs::remove_file(&path);
    let output =
        output.map_err(|error| format!("could not launch Windows spell checker: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("Windows spell checker exited with {}", output.status)
        } else {
            format!("Windows spell checker failed: {stderr}")
        });
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|error| format!("Windows spell checker returned non-UTF-8 output: {error}"))?;
    let mut ranges = Vec::new();
    let mut suggestions = Vec::new();
    let mut in_suggestions = false;
    for line in stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        if let Some(value) = line.strip_prefix("#preferred=") {
            tracing::debug!(target: "inkvault::spellcheck", languages = %value, "Windows preferred spell-check languages");
            continue;
        }
        if let Some(value) = line.strip_prefix("#supported=") {
            tracing::debug!(target: "inkvault::spellcheck", languages = %value, "Windows supported spell-check languages");
            continue;
        }
        if let Some(value) = line.strip_prefix("#used=") {
            tracing::debug!(target: "inkvault::spellcheck", languages = %value, "Windows spell-check languages used");
            continue;
        }
        if line == "#suggestions" {
            in_suggestions = true;
            continue;
        }
        if in_suggestions {
            // `word<TAB>guess<TAB>guess`. A line that does not even carry a word is dropped: the
            // ranges are what the editor's underlines need, and one unreadable correction must not
            // take the whole pass down with it.
            let mut fields = line.split('\t');
            let Some(word) = fields.next().filter(|word| !word.is_empty()) else {
                continue;
            };
            suggestions.push((word.to_owned(), fields.map(str::to_owned).collect()));
            continue;
        }
        let (start, length) = line
            .split_once(':')
            .ok_or_else(|| format!("invalid Windows spell-check range: {line}"))?;
        let start = start
            .parse::<usize>()
            .map_err(|error| format!("invalid Windows spell-check start: {error}"))?;
        let length = length
            .parse::<usize>()
            .map_err(|error| format!("invalid Windows spell-check length: {error}"))?;
        ranges.push(start..start.saturating_add(length));
    }
    Ok(SpellcheckScan {
        ranges,
        suggestions,
    })
}
