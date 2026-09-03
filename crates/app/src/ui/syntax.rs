use crate::ui::shell::{SYNTAX_COMMENT, SYNTAX_KEYWORD, SYNTAX_NUMBER, SYNTAX_STRING};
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
    RustLike,
    Python,
    Shell,
    Data,
    Markup,
    Plain,
}

#[must_use]
pub fn normalize_language(language: Option<&str>) -> Option<&'static str> {
    match language?.trim().to_ascii_lowercase().as_str() {
        "rs" | "rust" => Some("rust"),
        "js" | "javascript" | "jsx" => Some("javascript"),
        "ts" | "typescript" | "tsx" => Some("typescript"),
        "py" | "python" => Some("python"),
        "sh" | "bash" | "zsh" | "shell" => Some("shell"),
        "json" | "jsonc" => Some("json"),
        "yaml" | "yml" => Some("yaml"),
        "toml" => Some("toml"),
        "html" | "htm" => Some("html"),
        "xml" => Some("xml"),
        "css" => Some("css"),
        "md" | "markdown" => Some("markdown"),
        _ => None,
    }
}

fn family(language: Option<&str>) -> Family {
    match normalize_language(language) {
        Some("rust" | "javascript" | "typescript") => Family::RustLike,
        Some("python") => Family::Python,
        Some("shell") => Family::Shell,
        Some("json" | "yaml" | "toml") => Family::Data,
        Some("html" | "xml" | "css" | "markdown") => Family::Markup,
        _ => Family::Plain,
    }
}

#[must_use]
pub fn highlights(language: Option<&str>, text: &str) -> Vec<SyntaxHighlight> {
    let family = family(language);
    if family == Family::Plain || text.is_empty() {
        return Vec::new();
    }
    let mut candidates = Vec::<(usize, usize, u8, Rgba)>::new();

    let comment = match family {
        Family::Python | Family::Shell | Family::Data => hash_comment_re(),
        Family::RustLike => slash_comment_re(),
        Family::Markup => markup_comment_re(),
        Family::Plain => unreachable!(),
    };
    for found in comment.find_iter(text) {
        candidates.push((found.start(), found.end(), 0, SYNTAX_COMMENT));
    }
    for found in string_re().find_iter(text) {
        candidates.push((found.start(), found.end(), 1, SYNTAX_STRING));
    }
    for found in number_re().find_iter(text) {
        candidates.push((found.start(), found.end(), 2, SYNTAX_NUMBER));
    }

    let keyword = match family {
        Family::RustLike => Some(rust_like_keyword_re()),
        Family::Python => Some(python_keyword_re()),
        Family::Shell => Some(shell_keyword_re()),
        Family::Data | Family::Markup | Family::Plain => None,
    };
    if let Some(keyword) = keyword {
        for found in keyword.find_iter(text) {
            candidates.push((found.start(), found.end(), 3, SYNTAX_KEYWORD));
        }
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

fn string_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'"#).expect("valid string regex")
    })
}

fn number_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:0x[0-9A-Fa-f]+|\d+(?:\.\d+)?)\b").expect("valid number regex")
    })
}

fn slash_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//.*$").expect("valid slash comment regex"))
}

fn hash_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"#.*$").expect("valid hash comment regex"))
}

fn markup_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<!--.*?-->|/\*.*?\*/").expect("valid markup comment regex"))
}

fn rust_like_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:as|async|await|break|const|continue|crate|else|enum|export|extern|false|fn|for|from|function|if|impl|import|in|let|loop|match|mod|move|mut|new|null|pub|ref|return|self|Self|static|struct|super|trait|true|type|undefined|unsafe|use|var|where|while|yield)\b").expect("valid rust-like keyword regex"))
}

fn python_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:and|as|assert|async|await|break|class|continue|def|del|elif|else|except|False|finally|for|from|global|if|import|in|is|lambda|None|nonlocal|not|or|pass|raise|return|True|try|while|with|yield)\b").expect("valid python keyword regex"))
}

fn shell_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:case|do|done|elif|else|esac|export|fi|for|function|if|in|local|readonly|then|while)\b").expect("valid shell keyword regex"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_aliases_are_normalized() {
        assert_eq!(normalize_language(Some("RS")), Some("rust"));
        assert_eq!(normalize_language(Some("yml")), Some("yaml"));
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
}
