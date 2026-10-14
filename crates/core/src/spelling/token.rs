//! Scripts, tokens, and the correction window (handbook §7.1–7.2).
//!
//! Everything here works in **byte offsets into the string it was handed**. The caller owns the
//! mapping to absolute document offsets; keeping that out of the engine is what lets the same code
//! serve the popup (a 256-byte context) and the Linux highlight pass (a whole document).

use super::policy::{TOKEN_MAX_CHARS, TOKEN_MIN_CHARS, WINDOW_MAX_TOKENS};
use std::ops::Range;

/// The two scripts phase 1 knows. A language outside these needs an ADR (handbook §18.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Script {
    Latin,
    Cyrillic,
}

/// A run of letters of one script.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Byte range into the text this token was taken from.
    pub range: Range<usize>,
    pub script: Script,
}

/// The correction window: the trailing phrase the popup speaks about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    /// Byte range of the whole window, into the text `extract_window` was given.
    pub range: Range<usize>,
    /// The tokens of the window, left to right, at most [`WINDOW_MAX_TOKENS`].
    pub tokens: Vec<Token>,
}

/// The three things a character can be while a window is being read (handbook §7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CharClass {
    /// A letter of a script the engine knows.
    Letter(Script),
    /// A separator that stays *inside* the window text without breaking it.
    Transparent,
    /// Anything that ends the window: digits, code punctuation, another alphabet, `\n`.
    HardBreak,
}

/// A Unicode combining mark, in any of the standard combining blocks.
///
/// A token carrying one is never proposed (handbook §7.3 condition 1; decision D19 performs no NFC
/// normalisation, so a word spelled with a combining mark is simply left alone).
fn is_combining(ch: char) -> bool {
    matches!(ch,
        '\u{0300}'..='\u{036F}'
        | '\u{0483}'..='\u{0489}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FE20}'..='\u{FE2F}')
}

fn script_of(ch: char) -> Option<Script> {
    if ch.is_ascii_alphabetic() {
        Some(Script::Latin)
    } else if matches!(ch as u32, 0x0410..=0x044F | 0x0401 | 0x0451) {
        Some(Script::Cyrillic)
    } else {
        None
    }
}

/// The transparent separators of handbook §7.1: they are part of the window's *text* but do not end
/// it. `\n` is deliberately absent — it is a hard break, and it is checked before whitespace.
fn is_transparent(ch: char) -> bool {
    matches!(
        ch,
        '.' | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '('
            | ')'
            | '«'
            | '»'
            | '"'
            | '“'
            | '”'
            | '„'
            | '\''
            | '’'
            | '‘'
            | '-'
            | '–'
            | '—'
            | '…'
            | '*'
            | '~'
    ) || (ch.is_whitespace() && ch != '\n')
}

fn classify(ch: char) -> CharClass {
    if let Some(script) = script_of(ch) {
        CharClass::Letter(script)
    } else if ch == '\n' || is_combining(ch) {
        // A combining mark is a hard break, not a letter: that is how a word spelled with one stays
        // out of the window entirely rather than being read as its base letters.
        CharClass::HardBreak
    } else if is_transparent(ch) {
        CharClass::Transparent
    } else {
        // Digits, code punctuation, CJK, and anything else the engine does not recognise. Unknown
        // input is a boundary, never part of a word: failing closed is the whole policy here.
        CharClass::HardBreak
    }
}

/// What lies before a position once the transparent separators have been skipped.
enum Back {
    /// The start of the context.
    Start,
    /// A hard break.
    Break,
    /// A letter, at this character index.
    Letter(usize),
}

fn skip_back(chars: &[(usize, char)], mut at: usize) -> Back {
    loop {
        if at == 0 {
            return Back::Start;
        }
        match classify(chars[at - 1].1) {
            CharClass::Transparent => at -= 1,
            CharClass::HardBreak => return Back::Break,
            CharClass::Letter(_) => return Back::Letter(at - 1),
        }
    }
}

/// The largest run of `script` letters ending at character index `end`.
fn run_starting_backwards(chars: &[(usize, char)], end: usize, script: Script) -> usize {
    let mut start = end;
    while start > 0 && classify(chars[start - 1].1) == CharClass::Letter(script) {
        start -= 1;
    }
    start
}

/// Read the correction window out of `context` (handbook §7.1, algorithm verbatim).
///
/// `context` is the text of the line from its start up to and including the boundary character that
/// was just inserted, truncated to the handbook's 256-byte budget on a character boundary and
/// containing no `\n`. Returns `None` whenever the text does not end in a word — which is the common
/// case, because the boundary that triggered the request sits *after* the word.
#[must_use]
pub fn extract_window(context: &str) -> Option<Window> {
    let chars: Vec<(usize, char)> = context.char_indices().collect();
    if chars.is_empty() {
        return None;
    }

    // 1. Step back over the boundary and any other transparent separators.
    let last = match skip_back(&chars, chars.len()) {
        Back::Letter(index) => index,
        Back::Start | Back::Break => return None,
    };
    let CharClass::Letter(script) = classify(chars[last].1) else {
        return None;
    };

    // 2. The token ending at the boundary.
    let first = run_starting_backwards(&chars, last, script);

    // 3. Walk left while the phrase stays inside one script.
    let mut spans: Vec<(usize, usize)> = vec![(first, last)];
    let mut cursor = first;
    while spans.len() < WINDOW_MAX_TOKENS {
        let next = match skip_back(&chars, cursor) {
            Back::Letter(index) => index,
            Back::Start | Back::Break => break,
        };
        if classify(chars[next].1) != CharClass::Letter(script) {
            // A word of the other language ends the window (handbook §7.1).
            break;
        }
        let start = run_starting_backwards(&chars, next, script);
        spans.push((start, next));
        cursor = start;
    }
    spans.reverse();

    let window_start = chars[spans[0].0].0;
    let last_char = chars[last];
    let window_end = last_char.0 + last_char.1.len_utf8();
    let tokens = spans
        .iter()
        .map(|(start, end)| {
            let end_char = chars[*end];
            Token {
                range: chars[*start].0..end_char.0 + end_char.1.len_utf8(),
                script,
            }
        })
        .collect();

    Some(Window {
        range: window_start..window_end,
        tokens,
    })
}

fn push_token(
    out: &mut Vec<Token>,
    start: usize,
    end: usize,
    script: Option<Script>,
    count: usize,
) {
    if let Some(script) = script
        && (TOKEN_MIN_CHARS..=TOKEN_MAX_CHARS).contains(&count)
    {
        out.push(Token {
            range: start..end,
            script,
        });
    }
}

/// Every token of `text`, in order, with no window rule applied (handbook §7.8).
///
/// Used by the Linux highlight pass, where each token is judged on its own. A run followed by a
/// combining mark is dropped rather than reported, because the word as the user wrote it is not the
/// run the engine sees.
#[must_use]
pub fn scan_tokens(text: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let mut run_start = 0usize;
    let mut run_script: Option<Script> = None;
    let mut run_chars = 0usize;

    for (byte, ch) in text.char_indices() {
        match classify(ch) {
            CharClass::Letter(script) => {
                if run_script == Some(script) {
                    run_chars += 1;
                } else {
                    push_token(&mut out, run_start, byte, run_script, run_chars);
                    run_start = byte;
                    run_script = Some(script);
                    run_chars = 1;
                }
            }
            CharClass::Transparent | CharClass::HardBreak => {
                if !is_combining(ch) {
                    push_token(&mut out, run_start, byte, run_script, run_chars);
                }
                // A combining mark invalidates the run that just ended instead of merely ending it.
                run_script = None;
                run_chars = 0;
            }
        }
    }
    push_token(&mut out, run_start, text.len(), run_script, run_chars);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window_text<'a>(context: &'a str, window: &Window) -> &'a str {
        &context[window.range.clone()]
    }

    fn tokens_of<'a>(context: &'a str, window: &Window) -> Vec<&'a str> {
        window
            .tokens
            .iter()
            .map(|token| &context[token.range.clone()])
            .collect()
    }

    #[test]
    fn window_stops_at_script_change() {
        let context = "Я использую json тчерез ";
        let window = extract_window(context).expect("a window");
        assert_eq!(window_text(context, &window), "тчерез");
        assert_eq!(tokens_of(context, &window), ["тчерез"]);
    }

    #[test]
    fn window_covers_up_to_five_tokens_of_one_script() {
        let context = "раз два три четыре пять шесть ";
        let window = extract_window(context).expect("a window");
        assert_eq!(
            tokens_of(context, &window),
            ["два", "три", "четыре", "пять", "шесть"]
        );
        assert_eq!(window.tokens.len(), WINDOW_MAX_TOKENS);
    }

    #[test]
    fn window_never_exceeds_five_tokens() {
        for count in 1..12usize {
            let context = (0..count).map(|_| "слово").collect::<Vec<_>>().join(" ") + " ";
            let window = extract_window(&context).expect("a window");
            assert!(
                window.tokens.len() <= WINDOW_MAX_TOKENS,
                "{count} words produced {} tokens",
                window.tokens.len()
            );
        }
    }

    #[test]
    fn window_breaks_on_identifier_underscore() {
        let context = "the value snake_case ";
        let window = extract_window(context).expect("a window");
        assert_eq!(tokens_of(context, &window), ["case"]);
    }

    #[test]
    fn window_keeps_transparent_separators_inside_it() {
        let context = "что-то ";
        let window = extract_window(context).expect("a window");
        assert_eq!(tokens_of(context, &window), ["что", "то"]);
        assert_eq!(window_text(context, &window), "что-то");
    }

    #[test]
    fn window_is_none_without_a_trailing_word() {
        assert!(extract_window("").is_none());
        assert!(extract_window("   ").is_none());
        assert!(extract_window("123 ").is_none());
        assert!(extract_window("слово_").is_none());
        // A word spelled with a combining mark is not a word the engine reads.
        assert!(extract_window("cafe\u{301} ").is_none());
        // A word of the other script is a window on its own.
        assert_eq!(
            extract_window("json ").map(|window| window_text("json ", &window).to_owned()),
            Some("json".to_owned())
        );
    }

    #[test]
    fn scan_tokens_skips_short_runs_and_code_punctuation() {
        let text = "a ab abc abcd 12ab x_abc abcdef";
        let texts = scan_tokens(text)
            .iter()
            .map(|token| &text[token.range.clone()])
            .collect::<Vec<_>>();
        assert_eq!(texts, ["abc", "abcd", "abc", "abcdef"]);
    }

    #[test]
    fn scan_tokens_never_splits_a_utf8_scalar() {
        let text = "привет мир é ünïcode";
        for token in scan_tokens(text) {
            assert!(text.is_char_boundary(token.range.start));
            assert!(text.is_char_boundary(token.range.end));
        }
    }

    #[test]
    fn scan_tokens_drops_a_run_a_combining_mark_attaches_to() {
        assert!(scan_tokens("cafe\u{301}").is_empty());
        assert_eq!(scan_tokens("cafe\u{301} code").len(), 1);
    }

    #[test]
    fn a_token_longer_than_the_cap_is_not_a_token() {
        let long = "a".repeat(TOKEN_MAX_CHARS + 1);
        assert!(scan_tokens(&long).is_empty());
    }
}
