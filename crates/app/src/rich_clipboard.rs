//! Rich clipboard ingestion without introducing a second HTML/DOM runtime into the editor.
//!
//! GPUI 0.2.x exposes text/images on `ClipboardItem`, but not arbitrary MIME payloads. For an
//! explicit paste action we therefore query the platform clipboard for `text/html` when it is
//! available and convert the common rich-text subset to Markdown. Plain text remains the hard
//! fallback, so a platform bridge failure can never make paste unusable.
//!
//! `main.rs` declares this module as `#[cfg(test)]`, so in production only the converter half is
//! ever exercised and the platform bridge entry points have no non-test caller. They are kept
//! deliberately (they are the reference path for a future asynchronous "Paste as Markdown"
//! command), so dead-code analysis is silenced here rather than at each function.
#![allow(dead_code)]

#[cfg(target_os = "macos")]
use std::io::Write;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Stdio};

#[must_use]
pub fn markdown_from_rich_clipboard(plain_text: &str) -> Option<String> {
    let html = platform_html()?;
    let markdown = html_to_markdown(&html);
    let markdown = markdown.trim().to_owned();
    (!markdown.is_empty() && markdown != plain_text.trim()).then_some(markdown)
}

#[cfg(target_os = "macos")]
fn platform_html() -> Option<String> {
    // `NSPasteboard.PasteboardType.html` is not exposed by GPUI's ClipboardItem. AppleScript is a
    // small system-provided bridge and avoids adding an AppKit/Objective-C dependency just for an
    // explicit paste operation.
    let script = [
        "try",
        "set richData to the clipboard as «class HTML»",
        "return richData",
        "on error",
        "return \"\"",
        "end try",
    ];
    let mut command = Command::new("/usr/bin/osascript");
    for line in script {
        command.arg("-e").arg(line);
    }
    if let Some(html) = command
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|raw| decode_applescript_html_data(&raw))
    {
        return Some(html);
    }

    // Word/Pages and some Cocoa controls publish RTF without an HTML flavor. macOS ships both
    // commands, so convert that payload to HTML and feed the same Markdown pipeline.
    let rtf = Command::new("/usr/bin/pbpaste")
        .args(["-Prefer", "rtf"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success() && !output.stdout.is_empty())?
        .stdout;
    let mut child = Command::new("/usr/bin/textutil")
        .args(["-convert", "html", "-stdin", "-stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.as_mut()?.write_all(&rtf).ok()?;
    let output = child.wait_with_output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).ok())
        .flatten()
        .filter(|html| html.contains('<'))
}

fn decode_applescript_html_data(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.contains('<') {
        return Some(trimmed.to_owned());
    }

    let prefix = "«data HTML";
    let body = trimmed.strip_prefix(prefix)?.strip_suffix('»')?;
    let mut hex = String::with_capacity(body.len());
    for ch in body.chars() {
        if ch.is_ascii_hexdigit() {
            hex.push(ch);
        } else if !ch.is_whitespace() {
            return None;
        }
    }
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return None;
    }

    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().as_chunks::<2>().0.iter() {
        let pair = std::str::from_utf8(pair).ok()?;
        bytes.push(u8::from_str_radix(pair, 16).ok()?);
    }
    String::from_utf8(bytes)
        .ok()
        .filter(|html| html.contains('<'))
}

#[cfg(target_os = "linux")]
fn platform_html() -> Option<String> {
    let attempts: [(&str, &[&str]); 2] = [
        ("wl-paste", &["--no-newline", "--type", "text/html"]),
        (
            "xclip",
            &["-selection", "clipboard", "-t", "text/html", "-o"],
        ),
    ];
    attempts.into_iter().find_map(|(program, args)| {
        Command::new(program)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .filter(|html| !html.trim().is_empty())
    })
}

#[cfg(target_os = "windows")]
fn platform_html() -> Option<String> {
    // WinForms exposes the native CF_HTML payload without another crate. Keep the bridge scoped to
    // explicit paste and emit UTF-8 so Rust can consume it without a Windows-specific decoder.
    let script = concat!(
        "Add-Type -AssemblyName System.Windows.Forms; ",
        "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; ",
        "[System.Windows.Forms.Clipboard]::GetText(",
        "[System.Windows.Forms.TextDataFormat]::Html)"
    );
    Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .filter(|html| html.contains('<'))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn platform_html() -> Option<String> {
    None
}

#[derive(Clone, Copy, Debug)]
struct ListState {
    ordered: bool,
    next: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct InlineStyle {
    bold: bool,
    italic: bool,
    strike: bool,
}

impl InlineStyle {
    fn open(self, state: &mut HtmlMarkdown) {
        if self.strike {
            state.push_raw("~~");
        }
        if self.bold {
            state.push_raw("**");
        }
        if self.italic {
            state.push_raw("*");
        }
    }

    fn close(self, state: &mut HtmlMarkdown) {
        if self.italic {
            state.push_raw("*");
        }
        if self.bold {
            state.push_raw("**");
        }
        if self.strike {
            state.push_raw("~~");
        }
    }
}

#[derive(Default)]
struct HtmlMarkdown {
    out: String,
    list_stack: Vec<ListState>,
    list_item_content: Vec<bool>,
    links: Vec<Option<String>>,
    inline_styles: Vec<InlineStyle>,
    quote_depth: usize,
    pre_depth: usize,
    code_depth: usize,
    suppressed_depth: usize,
    table_row: Option<Vec<String>>,
    table_cell: Option<String>,
    table_row_all_header: bool,
    table_row_index: usize,
}

impl HtmlMarkdown {
    fn sink(&mut self) -> &mut String {
        self.table_cell.as_mut().unwrap_or(&mut self.out)
    }

    fn push_raw(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let quote_depth = self.quote_depth;
        let sink = self.sink();
        for part in text.split_inclusive('\n') {
            if sink.ends_with('\n') && quote_depth > 0 && part != "\n" {
                for _ in 0..quote_depth {
                    sink.push_str("> ");
                }
            }
            sink.push_str(part);
        }
    }

    fn newline(&mut self) {
        let sink = self.sink();
        if !sink.ends_with('\n') {
            sink.push('\n');
        }
    }

    fn paragraph_break(&mut self) {
        let sink = self.sink();
        while sink.ends_with(" \n") {
            sink.truncate(sink.len() - 2);
            sink.push('\n');
        }
        if !sink.ends_with('\n') {
            sink.push('\n');
        }
        if !sink.ends_with("\n\n") {
            sink.push('\n');
        }
    }

    fn list_continuation_prefix(&self) -> String {
        "    ".repeat(self.list_stack.len().max(1))
    }

    fn list_hard_break(&mut self) {
        let prefix = self.list_continuation_prefix();
        let sink = self.sink();
        while sink.ends_with(' ') {
            sink.pop();
        }
        sink.push_str("  \n");
        sink.push_str(&prefix);
    }

    fn list_paragraph_break(&mut self) {
        let prefix = self.list_continuation_prefix();
        let sink = self.sink();
        while sink.ends_with(' ') {
            sink.pop();
        }
        if !sink.ends_with('\n') {
            sink.push('\n');
        }
        sink.push_str(&prefix);
        sink.push('\n');
        sink.push_str(&prefix);
    }

    fn mark_list_item_content(&mut self) {
        if let Some(has_content) = self.list_item_content.last_mut() {
            *has_content = true;
        }
    }

    fn current_list_item_has_content(&self) -> bool {
        self.list_item_content.last().copied().unwrap_or(false)
    }

    fn text(&mut self, text: &str) {
        if self.suppressed_depth > 0 || text.is_empty() {
            return;
        }
        let decoded = decode_entities(text);
        if self.pre_depth > 0 {
            self.push_raw(&decoded);
            return;
        }
        let mut collapsed = String::with_capacity(decoded.len());
        let mut whitespace = false;
        for ch in decoded.chars() {
            if ch.is_whitespace() {
                whitespace = true;
                continue;
            }
            if whitespace && !collapsed.is_empty() {
                collapsed.push(' ');
            }
            whitespace = false;
            collapsed.push(ch);
        }
        if collapsed.is_empty() {
            if decoded.chars().any(char::is_whitespace)
                && self
                    .sink()
                    .chars()
                    .next_back()
                    .is_some_and(|last| matches!(last, '*' | '~' | '`' | '='))
            {
                self.push_raw(" ");
            }
            return;
        }
        self.mark_list_item_content();
        let escaped = if self.code_depth > 0 {
            collapsed.replace('`', "\\`")
        } else {
            escape_markdown_text(&collapsed)
        };
        let needs_space = self
            .sink()
            .chars()
            .next_back()
            .is_some_and(|last| !last.is_whitespace())
            && text.chars().next().is_some_and(char::is_whitespace);
        if needs_space {
            self.push_raw(" ");
        }
        self.push_raw(&escaped);
        if text.chars().next_back().is_some_and(char::is_whitespace) {
            self.push_raw(" ");
        }
    }

    fn open(&mut self, name: &str, attrs: &str) {
        if matches!(name, "script" | "style" | "noscript") {
            self.suppressed_depth += 1;
            return;
        }
        if self.suppressed_depth > 0 {
            return;
        }
        match name {
            "p" | "div" | "section" | "article" | "header" | "footer" => {
                if !self.list_item_content.is_empty() {
                    if self.current_list_item_has_content() {
                        self.list_paragraph_break();
                    }
                } else if !self.sink().trim().is_empty() {
                    self.paragraph_break();
                }
            }
            "span" => {
                let style = inline_style_from_attrs(attrs);
                // Separate adjacent semantic inline spans. Browsers commonly emit a literal
                // whitespace node between spans, but rich clipboard sources may collapse it.
                // Without this guard Markdown markers can merge (`***Bold***~~Strike~~`) and
                // change the meaning when pasted back.
                if self.inline_styles.is_empty()
                    && self
                        .sink()
                        .chars()
                        .next_back()
                        .is_some_and(|last| matches!(last, '*' | '~' | '`' | '='))
                {
                    self.push_raw(" ");
                }
                style.open(self);
                self.inline_styles.push(style);
            }
            "br" => {
                if self.list_item_content.is_empty() {
                    self.newline();
                } else {
                    self.list_hard_break();
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.paragraph_break();
                let level = name.as_bytes()[1].saturating_sub(b'0') as usize;
                self.push_raw(&"#".repeat(level.clamp(1, 6)));
                self.push_raw(" ");
            }
            "mark" => self.push_raw("=="),
            "strong" | "b" => self.push_raw("**"),
            "em" | "i" => self.push_raw("*"),
            "del" | "s" | "strike" => self.push_raw("~~"),
            "code" if self.pre_depth == 0 => {
                self.code_depth += 1;
                self.push_raw("`");
            }
            "pre" => {
                self.paragraph_break();
                self.push_raw("```\n");
                self.pre_depth += 1;
            }
            "blockquote" => {
                self.paragraph_break();
                self.quote_depth += 1;
            }
            "ul" => {
                self.newline();
                self.list_stack.push(ListState {
                    ordered: false,
                    next: 1,
                });
            }
            "ol" => {
                self.newline();
                let start = attr_value(attrs, "start")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(1);
                self.list_stack.push(ListState {
                    ordered: true,
                    next: start,
                });
            }
            "li" => {
                self.newline();
                let depth = self.list_stack.len().saturating_sub(1);
                self.push_raw(&"    ".repeat(depth));
                let marker = if let Some(list) = self.list_stack.last_mut() {
                    if list.ordered {
                        let marker = format!("{}. ", list.next);
                        list.next += 1;
                        marker
                    } else {
                        "- ".to_owned()
                    }
                } else {
                    "- ".to_owned()
                };
                self.push_raw(&marker);
                self.list_item_content.push(false);
            }
            "a" => {
                self.push_raw("[");
                self.links.push(attr_value(attrs, "href"));
            }
            "img" => {
                let src = attr_value(attrs, "src").unwrap_or_default();
                let alt = attr_value(attrs, "alt").unwrap_or_default();
                if !src.is_empty() {
                    self.mark_list_item_content();
                    self.push_raw(&format!("![{}]({})", escape_markdown_text(&alt), src));
                }
            }
            "hr" => {
                self.paragraph_break();
                self.push_raw("---\n\n");
            }
            "table" => {
                self.paragraph_break();
                self.table_row_index = 0;
            }
            "tr" => {
                self.table_row = Some(Vec::new());
                self.table_row_all_header = true;
            }
            "th" | "td" => {
                if name == "td" {
                    self.table_row_all_header = false;
                }
                self.table_cell = Some(String::new());
            }
            _ => {}
        }
    }

    fn close(&mut self, name: &str) {
        if matches!(name, "script" | "style" | "noscript") {
            self.suppressed_depth = self.suppressed_depth.saturating_sub(1);
            return;
        }
        if self.suppressed_depth > 0 {
            return;
        }
        match name {
            "p" | "div" | "section" | "article" | "header" | "footer" => {
                if self.list_item_content.is_empty() {
                    self.paragraph_break();
                }
            }
            "span" => {
                if let Some(style) = self.inline_styles.pop() {
                    style.close(self);
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self.paragraph_break(),
            "mark" => self.push_raw("=="),
            "strong" | "b" => self.push_raw("**"),
            "em" | "i" => self.push_raw("*"),
            "del" | "s" | "strike" => self.push_raw("~~"),
            "code" if self.pre_depth == 0 => {
                self.push_raw("`");
                self.code_depth = self.code_depth.saturating_sub(1);
            }
            "pre" => {
                self.pre_depth = self.pre_depth.saturating_sub(1);
                self.newline();
                self.push_raw("```\n\n");
            }
            "blockquote" => {
                self.quote_depth = self.quote_depth.saturating_sub(1);
                self.paragraph_break();
            }
            "ul" | "ol" => {
                self.list_stack.pop();
                if self.list_stack.is_empty() {
                    self.paragraph_break();
                } else {
                    self.newline();
                }
            }
            "li" => {
                self.list_item_content.pop();
                self.newline();
            }
            "a" => {
                let href = self.links.pop().flatten().unwrap_or_default();
                if href.is_empty() {
                    self.push_raw("]");
                } else {
                    self.push_raw(&format!("]({href})"));
                }
                self.mark_list_item_content();
            }
            "th" | "td" => {
                let cell = self
                    .table_cell
                    .take()
                    .unwrap_or_default()
                    .replace('\n', " ")
                    .trim()
                    .to_owned();
                if let Some(row) = self.table_row.as_mut() {
                    row.push(cell);
                }
            }
            "tr" => {
                if let Some(row) = self.table_row.take().filter(|row| !row.is_empty()) {
                    self.out.push_str("| ");
                    self.out.push_str(&row.join(" | "));
                    self.out.push_str(" |\n");
                    if self.table_row_index == 0 && self.table_row_all_header {
                        self.out.push_str("| ");
                        self.out.push_str(&vec!["---"; row.len()].join(" | "));
                        self.out.push_str(" |\n");
                    }
                    self.table_row_index += 1;
                }
            }
            "table" => self.paragraph_break(),
            _ => {}
        }
    }

    fn finish(mut self) -> String {
        while self.out.contains("\n\n\n") {
            self.out = self.out.replace("\n\n\n", "\n\n");
        }
        self.out.trim().to_owned()
    }
}

fn html_to_markdown(html: &str) -> String {
    let html = html_fragment(html);
    let mut state = HtmlMarkdown::default();
    let mut cursor = 0usize;
    while cursor < html.len() {
        let Some(relative) = html[cursor..].find('<') else {
            state.text(&html[cursor..]);
            break;
        };
        let tag_start = cursor + relative;
        state.text(&html[cursor..tag_start]);
        if html[tag_start..].starts_with("<!--") {
            if let Some(end) = html[tag_start + 4..].find("-->") {
                cursor = tag_start + 4 + end + 3;
                continue;
            }
            break;
        }
        let Some(tag_end) = find_tag_end(html, tag_start + 1) else {
            state.text(&html[tag_start..]);
            break;
        };
        let raw = html[tag_start + 1..tag_end].trim();
        cursor = tag_end + 1;
        if raw.is_empty() || raw.starts_with('!') || raw.starts_with('?') {
            continue;
        }
        let closing = raw.starts_with('/');
        let body = raw.trim_start_matches('/').trim();
        let self_closing = body.ends_with('/');
        let body = body.trim_end_matches('/').trim();
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let name = body[..name_end].to_ascii_lowercase();
        let attrs = body[name_end..].trim();
        if closing {
            state.close(&name);
        } else {
            state.open(&name, attrs);
            if self_closing && !matches!(name.as_str(), "br" | "img" | "hr" | "meta" | "link") {
                state.close(&name);
            }
        }
    }
    state.finish()
}

fn html_fragment(html: &str) -> &str {
    if let (Some(start), Some(end)) = (
        html.find("<!--StartFragment-->"),
        html.find("<!--EndFragment-->"),
    ) && start < end
    {
        return &html[start + "<!--StartFragment-->".len()..end];
    }
    if let Some(start) = html.find('<') {
        &html[start..]
    } else {
        html
    }
}

fn find_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut quote = None;
    for (index, byte) in bytes.iter().copied().enumerate().skip(start) {
        match (quote, byte) {
            (None, b'\'' | b'"') => quote = Some(byte),
            (Some(active), current) if active == current => quote = None,
            (None, b'>') => return Some(index),
            _ => {}
        }
    }
    None
}

fn attr_value(attrs: &str, name: &str) -> Option<String> {
    let bytes = attrs.as_bytes();
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let key_start = cursor;
        while cursor < bytes.len()
            && (bytes[cursor].is_ascii_alphanumeric()
                || matches!(bytes[cursor], b'-' | b'_' | b':'))
        {
            cursor += 1;
        }
        if key_start == cursor {
            cursor += 1;
            continue;
        }
        let key = &attrs[key_start..cursor];
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b'=' {
            continue;
        }
        cursor += 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let (value_start, value_end) =
            if cursor < bytes.len() && matches!(bytes[cursor], b'\'' | b'"') {
                let quote = bytes[cursor];
                cursor += 1;
                let start = cursor;
                while cursor < bytes.len() && bytes[cursor] != quote {
                    cursor += 1;
                }
                let end = cursor;
                cursor = (cursor + 1).min(bytes.len());
                (start, end)
            } else {
                let start = cursor;
                while cursor < bytes.len() && !bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                (start, cursor)
            };
        if key.eq_ignore_ascii_case(name) {
            return Some(decode_entities(&attrs[value_start..value_end]));
        }
    }
    None
}

fn inline_style_from_attrs(attrs: &str) -> InlineStyle {
    let Some(style) = attr_value(attrs, "style") else {
        return InlineStyle::default();
    };
    let mut result = InlineStyle::default();
    for declaration in style.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim().to_ascii_lowercase();
        let value = value.trim().to_ascii_lowercase();
        match property.as_str() {
            "font-weight" => {
                result.bold = value == "bold"
                    || value == "bolder"
                    || value
                        .parse::<u16>()
                        .ok()
                        .is_some_and(|weight| weight >= 600);
            }
            "font-style" => {
                result.italic = value.contains("italic") || value.contains("oblique");
            }
            "text-decoration" | "text-decoration-line" | "-webkit-text-decoration-line" => {
                result.strike = value.contains("line-through");
            }
            _ => {}
        }
    }
    result
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    while let Some(relative) = text[cursor..].find('&') {
        let start = cursor + relative;
        out.push_str(&text[cursor..start]);
        let Some(end_rel) = text[start + 1..].find(';') else {
            out.push_str(&text[start..]);
            return out;
        };
        let end = start + 1 + end_rel;
        let entity = &text[start + 1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(ch) = decoded {
            out.push(ch);
        } else {
            out.push_str(&text[start..=end]);
        }
        cursor = end + 1;
    }
    out.push_str(&text[cursor..]);
    out
}

fn escape_markdown_text(text: &str) -> String {
    // HTML already tells us which spans are semantic formatting. Escaping every Markdown
    // punctuation character changes browser text (for example citation brackets and literal `*`)
    // and is the reason InkVault paste diverged from Obsidian. Preserve text punctuation and only
    // protect a literal backslash, which would otherwise escape the next source character.
    text.replace('\\', "\\\\")
}

#[cfg(test)]
mod tests {
    use super::{decode_applescript_html_data, html_to_markdown};

    #[test]
    fn converts_common_rich_text_to_markdown() {
        let html = r#"<h2>Title</h2><p>Hello <strong>bold</strong> and <em>italics</em>.<br><a href="https://example.com">Link</a></p>"#;
        assert_eq!(
            html_to_markdown(html),
            "## Title\n\nHello **bold** and *italics*.\n[Link](https://example.com)"
        );
    }

    #[test]
    fn converts_nested_lists_and_entities() {
        let html = "<ul><li>A &amp; B</li><li>Second<ol start='3'><li>Inner</li></ol></li></ul>";
        let markdown = html_to_markdown(html);
        assert!(markdown.contains("- A & B"));
        assert!(markdown.contains("- Second"));
        assert!(markdown.contains("    3. Inner"));
    }

    #[test]
    fn converts_header_tables_to_gfm() {
        let html =
            "<table><tr><th>Name</th><th>Value</th></tr><tr><td>A</td><td>1</td></tr></table>";
        assert_eq!(
            html_to_markdown(html),
            "| Name | Value |\n| --- | --- |\n| A | 1 |"
        );
    }

    #[test]
    fn ignores_cf_html_prefix_and_script_contents() {
        let html =
            "Version:1.0<!--StartFragment--><p>Safe<script>alert(1)</script></p><!--EndFragment-->";
        assert_eq!(html_to_markdown(html), "Safe");
    }

    #[test]
    fn decodes_macos_applescript_html_data_payload() {
        let wrapped = "«data HTML3C703E48656C6C6F20D09CD0B8D1803C2F703E»";
        assert_eq!(
            decode_applescript_html_data(wrapped).as_deref(),
            Some("<p>Hello Мир</p>")
        );
    }

    #[test]
    fn converts_inline_css_rich_text_markers() {
        let html = concat!(
            r#"<p><span style="font-weight: 700; font-style: italic">Both</span> "#,
            r#"<span style="text-decoration: line-through">Gone</span></p>"#,
        );
        assert_eq!(html_to_markdown(html), "***Both*** ~~Gone~~");
    }
}

#[cfg(test)]
mod iteration_15_tests {
    use super::html_to_markdown;

    #[test]
    fn preserves_browser_citation_brackets_and_literal_stars() {
        let html = r#"<p>Text [<a href="https://one.test">1</a>, <a href="https://two.test">2</a>]</p><p>Expected behavior: * Token refresh</p>"#;
        assert_eq!(
            html_to_markdown(html),
            "Text [[1](https://one.test), [2](https://two.test)]\n\nExpected behavior: * Token refresh"
        );
    }

    #[test]
    fn generic_block_css_does_not_invent_semantic_bold_but_span_css_does() {
        let html = r#"<p style="font-weight:700">Visual heading only</p><p><span style="font-weight:700">Semantic rich span</span></p>"#;
        assert_eq!(
            html_to_markdown(html),
            "Visual heading only\n\n**Semantic rich span**"
        );
    }

    #[test]
    fn list_line_breaks_keep_obsidian_style_continuation_indent() {
        let html = r#"<ol><li><strong>Sign in:</strong><br>This is the reliable fix.</li></ol>"#;
        assert_eq!(
            html_to_markdown(html),
            "1. **Sign in:**  \n    This is the reliable fix."
        );
    }

    #[test]
    fn block_content_inside_list_stays_under_the_list_item() {
        let html = r#"<ul><li><p><a href="https://example.test"></a></p><p><img src="data:image/png;base64,AAAA" alt=""></p><p>Card text</p></li></ul>"#;
        let markdown = html_to_markdown(html);
        assert!(
            markdown.starts_with(
                "- [](https://example.test)\n    \n    ![](data:image/png;base64,AAAA)"
            )
        );
        assert!(markdown.contains("\n    \n    Card text"));
    }

    #[test]
    fn mark_tag_maps_to_obsidian_highlight_syntax() {
        let html = "<p><mark><strong>important</strong> text</mark></p>";
        assert_eq!(html_to_markdown(html), "==**important** text==");
    }
}
