use crate::ui::shell::{
    ACCENT, CODE, MARKDOWN_BLOCKQUOTE, MARKDOWN_HEADING, MARKDOWN_LINK, SYNTAX_COMMENT,
    SYNTAX_KEYWORD, SYNTAX_NUMBER, SYNTAX_STRING,
};
use gpui::Rgba;
use regex::Regex;
use std::{ops::Range, sync::OnceLock};

#[derive(Clone, Debug)]
pub struct SyntaxHighlight {
    pub range: Range<usize>,
    pub color: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    CStyle,
    Python,
    Shell,
    /// GDScript: `#` comments like Python, C-style strings/numbers and its own keyword set. It is
    /// not C-style because `//` is integer division in GDScript, not a comment (iteration 102,
    /// item 7).
    GDScript,
    HashData,
    Json,
    DashComment,
    Markup,
    /// A fenced block whose body is Markdown, e.g. ```markdown. Not a markup *dialect* — the
    /// constructs are Markdown's own, and they are drawn in the editor's Markdown palette so a
    /// sample fence looks like the note it demonstrates (iteration 86, item 6).
    Markdown,
    Plain,
}

/// Canonicalize the fenced-code aliases we can highlight without loading a language runtime.
///
/// This intentionally stays dependency-free: it runs only on visible code rows and uses cached
/// regexes. Grammar-quality highlighting remains a future opt-in tier rather than making every
/// InkVault build carry a broad syntax bundle.
#[must_use]
pub fn normalize_language(language: Option<&str>) -> Option<&'static str> {
    match language?.trim().to_ascii_lowercase().as_str() {
        "rs" | "rust" => Some("rust"),
        "js" | "javascript" | "jsx" => Some("javascript"),
        "ts" | "typescript" | "tsx" => Some("typescript"),
        "java" => Some("java"),
        "c" | "h" => Some("c"),
        "cpp" | "c++" | "cc" | "cxx" | "hpp" | "hxx" => Some("cpp"),
        "cs" | "csharp" | "c#" => Some("csharp"),
        "go" | "golang" => Some("go"),
        "kt" | "kts" | "kotlin" => Some("kotlin"),
        "swift" => Some("swift"),
        "php" => Some("php"),
        "py" | "python" => Some("python"),
        // Godot's language, aliased the way Godot itself writes it in a fence. It is a cheap
        // extension of the regex highlighter (one comment family and one keyword list), not a
        // grammar: `item 7` of iteration 102 asks for exactly that and no more.
        "gd" | "gdscript" => Some("gdscript"),
        "rb" | "ruby" => Some("ruby"),
        "sh" | "bash" | "zsh" | "shell" => Some("shell"),
        "json" | "jsonc" => Some("json"),
        "yaml" | "yml" => Some("yaml"),
        "toml" => Some("toml"),
        "sql" | "postgres" | "postgresql" | "sqlite" => Some("sql"),
        "lua" => Some("lua"),
        "html" | "htm" => Some("html"),
        "xml" => Some("xml"),
        "css" | "scss" | "sass" => Some("css"),
        "md" | "markdown" => Some("markdown"),
        _ => None,
    }
}

fn family(language: Option<&str>) -> Family {
    match normalize_language(language) {
        Some(
            "rust" | "javascript" | "typescript" | "java" | "c" | "cpp" | "csharp" | "go"
            | "kotlin" | "swift" | "php",
        ) => Family::CStyle,
        Some("python" | "ruby") => Family::Python,
        Some("gdscript") => Family::GDScript,
        Some("shell") => Family::Shell,
        Some("yaml" | "toml") => Family::HashData,
        Some("json") => Family::Json,
        Some("sql" | "lua") => Family::DashComment,
        // `markdown` used to fall into `Markup`, which knows only comments, strings and numbers —
        // so a ```markdown fence highlighted nothing a Markdown reader would recognise, and worse,
        // coloured `"quotes"` and `42` as if the sample were JavaScript (iteration 86, item 6).
        Some("markdown") => Family::Markdown,
        Some("html" | "xml" | "css") => Family::Markup,
        _ => Family::Plain,
    }
}

#[must_use]
pub fn highlights(language: Option<&str>, text: &str) -> Vec<SyntaxHighlight> {
    let family = family(language);
    if family == Family::Plain || text.is_empty() {
        return Vec::new();
    }
    if family == Family::Markdown {
        return markdown_highlights(text);
    }
    let mut candidates = Vec::<(usize, usize, u8, Rgba)>::new();

    let comment = match family {
        Family::CStyle => Some(c_style_comment_re()),
        Family::Python | Family::Shell | Family::HashData | Family::GDScript => {
            Some(hash_comment_re())
        }
        Family::DashComment => Some(dash_comment_re()),
        Family::Markup => Some(markup_comment_re()),
        Family::Json | Family::Markdown => None,
        Family::Plain => unreachable!(),
    };
    if let Some(comment) = comment {
        for found in comment.find_iter(text) {
            candidates.push((found.start(), found.end(), 0, SYNTAX_COMMENT.into()));
        }
    }
    for found in string_re().find_iter(text) {
        candidates.push((found.start(), found.end(), 1, SYNTAX_STRING.into()));
    }
    for found in number_re().find_iter(text) {
        candidates.push((found.start(), found.end(), 2, SYNTAX_NUMBER.into()));
    }

    let keyword = match family {
        Family::CStyle => Some(c_style_keyword_re()),
        Family::Python => Some(python_ruby_keyword_re()),
        Family::GDScript => Some(gdscript_keyword_re()),
        Family::Shell => Some(shell_keyword_re()),
        Family::DashComment => Some(sql_lua_keyword_re()),
        Family::HashData | Family::Json | Family::Markup | Family::Markdown | Family::Plain => None,
    };
    if let Some(keyword) = keyword {
        for found in keyword.find_iter(text) {
            candidates.push((found.start(), found.end(), 3, SYNTAX_KEYWORD.into()));
        }
    }

    // Earlier spans own overlapping text. This prevents comment/string contents from receiving
    // nested keyword colors while retaining a single cheap pass over each visible code line.
    candidates.sort_by_key(|(start, end, priority, _)| (*start, *priority, usize::MAX - *end));
    let mut out = Vec::new();
    let mut occupied_until = 0usize;
    for (start, end, _, color) in candidates {
        if start < occupied_until || start >= end {
            continue;
        }
        out.push(SyntaxHighlight {
            range: start..end,
            color,
        });
        occupied_until = end;
    }
    out
}

/// A fenced block whose language is `markdown`, drawn in the editor's own Markdown palette.
///
/// A ```markdown fence exists to *show* Markdown, so the sample has to look like the note it
/// demonstrates: headings in the heading colour, strong/emphasis weighted, inline code in the code
/// colour, links in the link colour, list markers and quote markers as markers. Before iteration 86
/// this language fell into `Family::Markup`, which coloured `<!-- -->`, `"strings"` and `42` and
/// nothing else — so a Markdown sample was indistinguishable from plain text, and its prose quotes
/// were coloured as if they were string literals.
///
/// The pass is one cheap regex sweep per construct over a single visible row, the same shape as the
/// other families: candidates are collected with a priority and resolved by "the earliest span that
/// does not overlap one already taken", so `**bold**` cannot also become `*bold*` and a link's
/// destination is not re-read as emphasis.
fn markdown_highlights(text: &str) -> Vec<SyntaxHighlight> {
    let mut candidates = Vec::<(usize, usize, u8, Rgba)>::new();
    let mut push = |found: &regex::Match<'_>, priority: u8, color: Rgba| {
        candidates.push((found.start(), found.end(), priority, color));
    };

    for found in md_comment_re().find_iter(text) {
        push(&found, 0, SYNTAX_COMMENT.into());
    }
    for found in md_inline_code_re().find_iter(text) {
        push(&found, 1, CODE.into());
    }
    for found in md_heading_re().find_iter(text) {
        push(&found, 1, MARKDOWN_HEADING.into());
    }
    // A quote or list marker is a marker: the accent, exactly as the projection paints the `-` of a
    // list item in the note itself.
    for found in md_quote_marker_re().find_iter(text) {
        push(&found, 2, MARKDOWN_BLOCKQUOTE.into());
    }
    for found in md_list_marker_re().find_iter(text) {
        push(&found, 2, ACCENT.into());
    }
    for found in md_link_re().captures_iter(text) {
        if let Some(label) = found.get(1) {
            push(&label, 2, MARKDOWN_LINK.into());
        }
        if let Some(destination) = found.get(2) {
            push(&destination, 3, SYNTAX_COMMENT.into());
        }
    }
    // No emphasis/strong scans here: this highlighter only runs on fenced code-block bodies
    // (including ```markdown samples), where `_` and `*` are literal bytes — a filename such as
    // `comms_stage16_mesh_crypto.svg` must stay one unbroken code token. Prose emphasis is parsed
    // by the display-map projection, which also enforces CommonMark's intraword underscore rule.
    for found in md_strike_re().find_iter(text) {
        push(&found, 3, SYNTAX_COMMENT.into());
    }

    candidates.sort_by_key(|(start, end, priority, _)| (*start, *priority, usize::MAX - *end));
    let mut out = Vec::new();
    let mut occupied_until = 0usize;
    for (start, end, _, color) in candidates {
        if start < occupied_until || start >= end {
            continue;
        }
        out.push(SyntaxHighlight {
            range: start..end,
            color,
        });
        occupied_until = end;
    }
    out
}

fn md_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<!--.*?-->").expect("valid Markdown comment regex"))
}

fn md_inline_code_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"`[^`\n]*`").expect("valid Markdown inline-code regex"))
}

fn md_heading_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^[ \t]{0,3}#{1,6}(?:[ \t].*)?$").expect("valid Markdown heading regex")
    })
}

fn md_quote_marker_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^[ \t]{0,3}>[ \t]?").expect("valid Markdown quote regex"))
}

fn md_list_marker_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]").expect("valid Markdown list regex")
    })
}

fn md_link_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\[([^\]\n]*)\]\(([^)\n]*)\)").expect("valid Markdown link regex")
    })
}

fn md_strike_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"~~([^~\n]+)~~").expect("valid Markdown strike regex"))
}

fn string_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'"#).expect("valid string regex")
    })
}

fn number_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:0x[0-9A-Fa-f]+|0b[01]+|\d+(?:\.\d+)?)\b").expect("valid number regex")
    })
}

fn c_style_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//.*$|/\*.*?\*/").expect("valid C-style comment regex"))
}

fn hash_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // `(?m)`: a `#` comment runs to the end of **its line**, not to the end of the visible row.
    // Without it only the last line of a multi-line fence could ever carry a comment.
    RE.get_or_init(|| Regex::new(r"(?m)#.*$").expect("valid hash comment regex"))
}

fn dash_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"--.*$").expect("valid dash comment regex"))
}

fn markup_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<!--.*?-->|/\*.*?\*/").expect("valid markup comment regex"))
}

fn c_style_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\b(?:abstract|as|async|await|auto|break|case|catch|class|const|continue|crate|default|defer|delete|do|dynamic|else|enum|export|extends|extern|false|final|finally|fn|for|foreach|from|func|function|go|goto|if|impl|implements|import|in|interface|internal|is|let|loop|match|mod|move|mut|namespace|native|new|nil|null|operator|override|package|private|protected|protocol|pub|public|ref|return|self|Self|sizeof|static|struct|super|switch|synchronized|template|this|throw|throws|trait|true|try|type|typedef|typeof|undefined|union|unsafe|use|using|var|virtual|void|volatile|where|while|yield)\b",
        )
        .expect("valid C-style keyword regex")
    })
}

fn python_ruby_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:and|as|assert|async|await|begin|break|case|class|continue|def|defined|del|do|elif|else|elsif|end|ensure|except|False|false|finally|for|from|global|if|import|in|is|lambda|module|next|nil|None|nonlocal|not|or|pass|raise|redo|rescue|retry|return|self|super|then|True|true|try|unless|until|when|while|with|yield)\b")
            .expect("valid Python/Ruby keyword regex")
    })
}

fn gdscript_keyword_re() -> &'static Regex {
    static KEYWORD: OnceLock<Regex> = OnceLock::new();
    KEYWORD.get_or_init(|| {
        Regex::new(
            r"\b(?:func|var|const|signal|extends|class_name|onready|export|tool|static|enum|match|break|continue|pass|return|if|elif|else|for|while|in|is|as|and|or|not|self|true|false|null|await|yield|preload|load|assert|super|void)\b",
        )
        .expect("valid GDScript keyword regex")
    })
}

fn shell_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:case|do|done|elif|else|esac|export|fi|for|function|if|in|local|readonly|select|then|time|until|while)\b").expect("valid shell keyword regex"))
}

fn sql_lua_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:and|as|begin|break|by|case|create|delete|do|else|elseif|end|false|for|from|function|group|having|if|in|insert|into|join|local|nil|not|null|on|or|order|repeat|return|select|then|true|until|update|values|when|where|while)\b")
            .expect("valid SQL/Lua keyword regex")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_aliases_are_normalized() {
        assert_eq!(normalize_language(Some("RS")), Some("rust"));
        assert_eq!(normalize_language(Some("GD")), Some("gdscript"));
        assert_eq!(normalize_language(Some("gdscript")), Some("gdscript"));
        assert_eq!(normalize_language(Some("yml")), Some("yaml"));
        assert_eq!(normalize_language(Some("c++")), Some("cpp"));
        assert_eq!(normalize_language(Some("C#")), Some("csharp"));
        assert_eq!(normalize_language(Some("unknown")), None);
    }

    #[test]
    fn rust_highlights_keywords_strings_numbers_and_comments_without_overlap() {
        let spans = highlights(Some("rust"), "let n = 42; // value");
        assert!(spans.len() >= 3);
        for pair in spans.windows(2) {
            assert!(pair[0].range.end <= pair[1].range.start);
        }
    }

    #[test]
    fn java_python_and_sql_fences_receive_language_specific_spans() {
        let java = highlights(Some("java"), "public class Demo { // note");
        let python = highlights(Some("python"), "def value(): # note");
        let sql = highlights(Some("sql"), "SELECT value FROM items -- note");
        assert!(java.len() >= 3);
        assert!(python.len() >= 2);
        assert!(sql.len() >= 3);
    }

    /// GDScript is a fence the regex tier can highlight cheaply: `#` comments, strings/numbers and
    /// its own keywords, without `//` being mistaken for a comment.
    #[test]
    fn a_gdscript_fence_highlights_comments_and_its_own_keywords() {
        let text = "extends Node\nfunc _ready():\n    # note\n    var x = 1\n";
        let spans = highlights(Some("gdscript"), text);
        assert!(spans.iter().any(|span| span.color == SYNTAX_COMMENT.into()));
        assert!(spans.iter().any(|span| span.color == SYNTAX_KEYWORD.into()));
        assert!(spans.iter().any(|span| span.color == SYNTAX_NUMBER.into()));
        // `//` is integer division in GDScript, so the C-style comment regex must not claim it.
        let division = "var half = 4 // 2";
        assert!(
            !highlights(Some("gdscript"), division)
                .iter()
                .any(|span| span.color == SYNTAX_COMMENT.into())
        );
    }

    #[test]
    fn unknown_fence_stays_plain_instead_of_guessing_a_language() {
        assert!(highlights(Some("brainfuck"), "+[-->-[>>+>-----<<]<--<---]>").is_empty());
    }
}

#[cfg(test)]
mod markdown_tests {
    use super::*;
    use crate::ui::shell::{MARKDOWN_EMPHASIS, MARKDOWN_STRONG};

    fn coloured(text: &str, needle: &str) -> Option<Rgba> {
        let start = text.find(needle)?;
        let range = start..start + needle.len();
        highlights(Some("markdown"), text)
            .into_iter()
            .find(|span| span.range.start <= range.start && range.end <= span.range.end)
            .map(|span| span.color)
    }

    /// A ```markdown fence used to be highlighted as if it were markup, which knows only comments,
    /// strings and numbers: `# Title` stayed body-coloured and `"quotes"` in the prose went green.
    #[test]
    fn a_markdown_fence_is_highlighted_as_markdown() {
        let text = "# Title";
        assert_eq!(coloured(text, "# Title"), Some(MARKDOWN_HEADING.into()));
    }

    #[test]
    fn markdown_code_block_samples_colour_code_links_and_markers_without_emphasis() {
        assert_eq!(
            coloured("run `cargo test` now", "`cargo test`"),
            Some(CODE.into())
        );
        assert_eq!(
            coloured("see [guide](docs/guide.md)", "guide"),
            Some(MARKDOWN_LINK.into())
        );
        assert_eq!(coloured("- item", "- "), Some(ACCENT.into()));
        assert_eq!(coloured("> quoted", "> "), Some(MARKDOWN_BLOCKQUOTE.into()));
    }

    /// A fenced Markdown sample is still code, so `_` and `*` inside it are literal. In particular
    /// `[[media/comms_stage16_mesh_crypto.svg]]` must not colour `_stage16_` as emphasis between
    /// the underscores of one continuous filename.
    #[test]
    fn markdown_code_blocks_never_treat_underscores_or_asterisks_as_emphasis() {
        let text = "- Этап 16 -> ![[media/comms_stage16_mesh_crypto.svg]] **bold** *italic*";
        let spans = highlights(Some("markdown"), text);
        for needle in ["_stage16_", "**bold**", "*italic*"] {
            let start = text.find(needle).expect("fixture contains the needle");
            let range = start..start + needle.len();
            assert!(
                spans
                    .iter()
                    .all(|span| span.range.end <= range.start || span.range.start >= range.end),
                "{needle} gained a highlight inside the code sample: {spans:?}"
            );
        }
        let teal: Rgba = MARKDOWN_EMPHASIS.into();
        let strong: Rgba = MARKDOWN_STRONG.into();
        assert!(
            !spans
                .iter()
                .any(|span| (span.color == teal || span.color == strong) && span.range.start >= 2),
            "code sample gained emphasis spans: {spans:?}"
        );
        assert_eq!(coloured(text, "_stage16_"), None);
        assert_eq!(coloured("filename n_name_m", "n_name_m"), None);
    }

    /// Prose quotes are not string literals, and a number in a sentence is not code.
    #[test]
    fn markdown_prose_keeps_its_quotes_and_numbers_plain() {
        let text = "He said \"no\" 42 times";
        assert!(highlights(Some("markdown"), text).is_empty());
    }
}
