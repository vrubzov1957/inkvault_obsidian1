//! Rich clipboard ingestion without introducing a second HTML/DOM runtime into the editor.
//!
//! GPUI exposes text, images and external file paths on `ClipboardItem`, but not arbitrary MIME
//! payloads, so the editor paste path asks the platform for the clipboard's `text/html` flavour
//! and converts the common rich-text subset to Markdown. Plain text stays the hard fallback: a read
//! that fails, returns nothing, or converts to the text the clipboard already offers must never make
//! paste unusable or reformat something the user expected to land verbatim.
//!
//! Iteration 41 took this module out of the paste path because the platform read spawned a helper
//! process on the foreground input handler -- about 120 ms per read on macOS, paid on *every*
//! paste, including the overwhelmingly common case of a plain-text clipboard. The macOS read is now
//! in-process ([`macos_pasteboard`], tens of microseconds), so conversion happens synchronously and
//! `Cmd+V` behaves the way a Markdown editor is expected to behave. `Shift+Cmd+V` inserts the
//! clipboard literally for the cases where conversion is not wanted.

#[cfg(target_os = "macos")]
use std::io::Write;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Stdio};

/// Whether [`platform_html`] can read the clipboard without starting a helper process, and
/// therefore whether the synchronous paste handler may convert rich content at all.
///
/// macOS reads `NSPasteboard` in-process. The Windows bridge spawns PowerShell (~200-400 ms) and
/// the Linux bridges spawn `wl-paste`/`xclip`; neither can run on the foreground input path without
/// reintroducing exactly the delay this module exists to remove. Those platforms keep literal paste
/// and their bridges stay reachable from tests only, until an in-process read lands for them:
///
/// * **Windows** — `GetClipboardData` for the registered `"HTML Format"` clipboard format, through
///   the `windows` crate, in the same shape as [`macos_pasteboard`]: one small module carrying the
///   single audited `#[allow(unsafe_code)]`, then flip this constant. `CF_HTML` carries a byte
///   offset header before the markup, so the reader has to skip to the `StartHTML` fragment.
/// * **Linux** — no in-process X11/Wayland binding exists in this workspace and `wl-paste`/`xclip`
///   are already the cheapest option available, so this stays literal until one is added.
pub const PASTE_READS_RICH_TEXT: bool = cfg!(target_os = "macos");

/// Converts the clipboard's rich flavour to Markdown, or `None` when there is nothing to convert.
///
/// `None` means "insert `plain_text` verbatim", and it is the answer in three cases: the platform
/// read failed, the clipboard carries no rich flavour, or the conversion produced exactly the plain
/// text the clipboard already offers -- in which case converting could only reformat it.
#[must_use]
pub fn markdown_from_rich_clipboard(plain_text: &str) -> Option<String> {
    platform_html().and_then(|html| markdown_replacement(&html, plain_text))
}

/// The decision half of [`markdown_from_rich_clipboard`], split out from the clipboard read so it
/// can be tested directly. This is where the Iteration 41 complaint actually lived: the old code
/// replaced the clipboard's plain text with the conversion whenever the two differed, with no way
/// to ask for the literal text instead.
fn markdown_replacement(html: &str, plain_text: &str) -> Option<String> {
    let markdown = html_to_markdown(html);
    let markdown = markdown.trim().to_owned();
    (!markdown.is_empty() && markdown != plain_text.trim()).then_some(markdown)
}

/// [`markdown_from_rich_clipboard`] for the synchronous paste handler, which may only call it where
/// the read is in-process (see [`PASTE_READS_RICH_TEXT`]).
#[must_use]
pub fn markdown_for_paste(plain_text: &str) -> Option<String> {
    if !PASTE_READS_RICH_TEXT {
        return None;
    }
    markdown_from_rich_clipboard(plain_text)
}

#[cfg(target_os = "macos")]
fn platform_html() -> Option<String> {
    if let Some(html) = macos_pasteboard::read(macos_pasteboard::Flavour::Html) {
        return Some(html);
    }
    // Word and Pages publish RTF, and some Cocoa controls publish it without an HTML flavour. The
    // presence check above is in-process and costs microseconds, so the one helper process left on
    // this path -- `textutil` -- runs only when the clipboard genuinely carries RTF and no HTML.
    // That is rare enough to pay ~55 ms for; a plain-text clipboard never reaches this line.
    macos_pasteboard::read(macos_pasteboard::Flavour::Rtf).and_then(|rtf| rtf_to_html(&rtf))
}

/// Converts an RTF payload to HTML so it can share the Markdown pipeline.
#[cfg(target_os = "macos")]
fn rtf_to_html(rtf: &str) -> Option<String> {
    let mut child = Command::new("/usr/bin/textutil")
        .args(["-convert", "html", "-stdin", "-stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.as_mut()?.write_all(rtf.as_bytes()).ok()?;
    let output = child.wait_with_output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).ok())
        .flatten()
        .filter(|html| html.contains('<'))
}

/// The single place in this workspace that is allowed to use `unsafe`.
///
/// GPUI's `ClipboardItem` carries text, images and external file paths, but no HTML flavour, so
/// the clipboard's HTML flavour has to come from AppKit directly. The alternative was
/// `/usr/bin/osascript`, which measured ~120 ms per read because it starts an AppleScript
/// interpreter and marshals the payload through a `data HTML` hex envelope; this reads the same
/// pasteboard in tens of microseconds. The exception
/// is a whole module rather than a single function so the audit can pin it by path, and
/// `unsafe_code` stays `deny` in every other crate and module of the workspace.
#[cfg(target_os = "macos")]
mod macos_pasteboard {
    #![allow(unsafe_code)]
    // `NSFilenamesPboardType` is deprecated in favour of per-item `public.file-url` pasteboard
    // items, but Finder still publishes the deprecated key for a multi-file copy and it is the only
    // flavour that carries the paths rather than opaque file-reference URLs.
    #![allow(deprecated)]

    use crate::platform::open_requests::file_url_to_path;
    use objc2_app_kit::{
        NSFilenamesPboardType, NSPasteboard, NSPasteboardTypeFileURL, NSPasteboardTypeHTML,
        NSPasteboardTypeRTF,
    };
    use objc2_foundation::{NSArray, NSString};
    use std::path::PathBuf;

    /// A pasteboard flavour this module knows how to read as UTF-8 text.
    #[derive(Clone, Copy, Debug)]
    pub(super) enum Flavour {
        Html,
        Rtf,
    }

    /// Reads one pasteboard flavour, or `None` when the clipboard does not carry it.
    ///
    /// `generalPasteboard` is a process-wide singleton AppKit already owns, so there is no object
    /// to retain and no autorelease pool to manage: the `NSString` is copied into a Rust `String`
    /// before the call returns, and nothing borrowed from AppKit outlives it.
    pub(super) fn read(flavour: Flavour) -> Option<String> {
        let pasteboard = NSPasteboard::generalPasteboard();
        // The pasteboard type constants are `extern` statics, so merely naming one is an unsafe
        // operation. That single expression is the entire reason this module carries the allowance.
        let data_type = unsafe {
            match flavour {
                Flavour::Html => NSPasteboardTypeHTML,
                Flavour::Rtf => NSPasteboardTypeRTF,
            }
        };
        pasteboard
            .stringForType(data_type)
            .map(|value| value.to_string())
    }

    /// The files a Finder copy put on the pasteboard, in the order the Finder listed them.
    ///
    /// GPUI reads a string before an image, and a copied file carries its **name** as a string and
    /// its bytes as TIFF/PNG flavours. `read_from_clipboard` therefore answers with the name and the
    /// image never arrives. The file list is the missing half: `NSFilenamesPboardType` is the
    /// pasteboard's own array of absolute paths, which is exactly what a paste of a copied file
    /// needs, and `public.file-url` is the fallback for a single file from an app that only writes
    /// the modern flavour.
    pub(super) fn file_paths() -> Vec<PathBuf> {
        let pasteboard = NSPasteboard::generalPasteboard();
        let mut paths = Vec::new();
        unsafe {
            if let Some(list) = pasteboard.propertyListForType(NSFilenamesPboardType)
                && let Some(list) = list.downcast_ref::<NSArray>()
            {
                for entry in list.iter() {
                    if let Some(path) = entry.downcast_ref::<NSString>() {
                        paths.push(PathBuf::from(path.to_string()));
                    }
                }
            }
            if paths.is_empty()
                && let Some(url) = pasteboard.stringForType(NSPasteboardTypeFileURL)
                && let Some(path) = file_url_to_path(&url.to_string())
            {
                paths.push(path);
            }
        }
        paths
    }
}

/// Absolute paths of files copied in the operating system's file manager.
///
/// Empty off macOS: the other platforms' paste paths do not expose a file list this module can
/// read synchronously, and inventing one would be a second paste mechanism. The caller still
/// accepts an image flavour where the platform carries one.
#[cfg(target_os = "macos")]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    macos_pasteboard::file_paths()
}

#[cfg(not(target_os = "macos"))]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    Vec::new()
}

/// Linux rich read, through the desktop clipboard tools.
///
/// Not on the paste path yet: this starts a helper process, so [`PASTE_READS_RICH_TEXT`] keeps the
/// synchronous handler on literal paste here. Kept because it is the correct payload source for the
/// day a native X11/Wayland binding replaces it.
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

/// Windows rich read, through PowerShell and the WinForms clipboard.
///
/// Not on the paste path yet: starting PowerShell costs hundreds of milliseconds, which is exactly
/// why [`PASTE_READS_RICH_TEXT`] is false here. This is the working reference for the in-process
/// port described there -- `GetClipboardData` for the registered `"HTML Format"` clipboard format,
/// in the same shape as the macOS module above. WinForms returns the native `CF_HTML` payload
/// unchanged, so a port must skip its byte-offset header and decode from `StartHTML`.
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
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // This runs on the foreground paste path: without the flag every paste flashes a terminal.
    crate::platform::hide_console_window(&mut command);
    command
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InlineStyle {
    highlight: bool,
    strike: bool,
    bold: bool,
    italic: bool,
}

impl InlineStyle {
    fn bold() -> Self {
        Self {
            bold: true,
            ..Self::default()
        }
    }

    fn italic() -> Self {
        Self {
            italic: true,
            ..Self::default()
        }
    }

    fn strike() -> Self {
        Self {
            strike: true,
            ..Self::default()
        }
    }

    fn highlight() -> Self {
        Self {
            highlight: true,
            ..Self::default()
        }
    }

    /// Whether this style contributes any Markdown delimiter at all.
    fn is_plain(self) -> bool {
        !(self.highlight || self.strike || self.bold || self.italic)
    }

    /// The style that is in force once this one is added to `outer`.
    fn resolved_over(self, outer: Self) -> Self {
        Self {
            highlight: self.highlight || outer.highlight,
            strike: self.strike || outer.strike,
            bold: self.bold || outer.bold,
            italic: self.italic || outer.italic,
        }
    }

    /// The part of this style that `outer` does not already carry -- what an element actually
    /// *adds* at this point in the document.
    ///
    /// This is the whole reason `<strong><span style="font-weight: 700">text</span></strong>` no
    /// longer pastes as `****text****`: the span restates bold that the `strong` already opened, so
    /// it adds nothing and writes no delimiter of its own.
    fn added_over(self, outer: Self) -> Self {
        Self {
            highlight: self.highlight && !outer.highlight,
            strike: self.strike && !outer.strike,
            bold: self.bold && !outer.bold,
            italic: self.italic && !outer.italic,
        }
    }

    /// The delimiter this style opens with, outermost first (`==~~**` for highlight + strike + bold).
    fn opening_marker(self) -> String {
        let mut marker = String::new();
        if self.highlight {
            marker.push_str("==");
        }
        if self.strike {
            marker.push_str("~~");
        }
        if self.bold {
            marker.push_str("**");
        }
        if self.italic {
            marker.push('*');
        }
        marker
    }

    /// The delimiter that closes the same style, innermost first.
    fn closing_marker(self) -> String {
        let mut marker = String::new();
        if self.italic {
            marker.push('*');
        }
        if self.bold {
            marker.push_str("**");
        }
        if self.strike {
            marker.push_str("~~");
        }
        if self.highlight {
            marker.push_str("==");
        }
        marker
    }
}

/// One emphasis element, from its opening tag to its closing tag.
///
/// The opening delimiter is written lazily, when the first real content arrives, so that whitespace
/// carried inside the tag stays outside the delimiter. Markdown only reads `**text**` as emphasis
/// while the delimiters touch the text, so `<strong> bold </strong>` has to become `**bold**` --
/// emitting `** bold **` instead leaves the reader unable to tell whether the bold starts at the
/// opening delimiter or ends at the closing one, and renders as literal asterisks.
///
/// `previous` is the resolved style from before this element opened. Closing restores it, which is
/// what lets an element that added nothing (a redundant `<span>` inside `<strong>`) still be popped
/// without disturbing the style its parent established.
struct EmphasisFrame {
    opening: String,
    closing: String,
    written: bool,
    previous: InlineStyle,
}

#[derive(Default)]
struct HtmlMarkdown {
    out: String,
    list_stack: Vec<ListState>,
    list_item_content: Vec<bool>,
    links: Vec<Option<String>>,
    inline_styles: Vec<InlineStyle>,
    /// The style actually in force at the cursor, after every enclosing element has been applied.
    resolved: InlineStyle,
    /// Every emphasis element currently open, outermost first. Delimiters are written from here
    /// once there is content for them to hug.
    emphasis: Vec<EmphasisFrame>,
    /// A space the source earned but that has not been placed yet, because only the next write
    /// decides which side of an emphasis delimiter it belongs on.
    pending_space: bool,
    quote_depth: usize,
    pre_depth: usize,
    /// How many open elements carry `white-space: pre` (or `pre-wrap`) in their own CSS.
    ///
    /// Every code-ish clipboard payload that does not use `<pre>` marks its block this way — VS Code
    /// publishes `<div style="…;white-space: pre;">` with one inner `<div>` per line — so a reader
    /// that only recognises the `<pre>` tag collapses the indentation it was meant to keep and opens
    /// a paragraph break between lines that are one line apart (iteration 79, item 9).
    pre_style_depth: usize,
    /// One entry per element the parser opened, in order, saying whether that element asked for
    /// preserved whitespace. A stack rather than a bare counter because `close` has no attributes:
    /// without it, the first closing `</div>` would decrement a depth some *other* element raised.
    pre_style_stack: Vec<bool>,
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
        self.push_raw_with(text, true);
    }

    /// Writes a delimiter without first placing the held-back space. A closing delimiter has to
    /// touch the content it closes, so any space earned inside the element belongs after it.
    fn push_marker(&mut self, marker: &str) {
        self.push_raw_with(marker, false);
    }

    fn push_raw_with(&mut self, text: &str, place_pending_space: bool) {
        if text.is_empty() {
            return;
        }
        if place_pending_space {
            self.flush_pending_space();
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

    /// Writes the space the source earned, unless the sink already separates the two sides --
    /// either nothing precedes it, or it ends in a newline.
    fn flush_pending_space(&mut self) {
        if !self.pending_space {
            return;
        }
        self.pending_space = false;
        if self
            .sink()
            .chars()
            .next_back()
            .is_some_and(|last| !last.is_whitespace())
        {
            self.sink().push(' ');
        }
    }

    /// Opens an emphasis element. Nothing is written yet; [`Self::write_emphasis_openers`] emits
    /// the delimiter once there is content for it to hug.
    ///
    /// Only the part of `style` that is not already in force is written. That is what keeps a
    /// redundant restatement of the same style -- `<strong><span style="font-weight: 700">`, which
    /// is exactly what Google Docs and several other editors put on the clipboard -- from producing
    /// `****text****` instead of `**text**`.
    fn open_emphasis(&mut self, style: InlineStyle) {
        let added = style.added_over(self.resolved);
        let previous = self.resolved;
        self.resolved = style.resolved_over(previous);
        if style.is_plain() {
            return;
        }
        if added.is_plain() {
            // Still a frame, so the matching close pops in order, but it writes no delimiter.
            self.emphasis.push(EmphasisFrame {
                opening: String::new(),
                closing: String::new(),
                written: true,
                previous,
            });
            return;
        }
        self.push_emphasis_frame(&added.opening_marker(), &added.closing_marker(), previous);
    }

    /// Opens an element whose delimiters are not one of the four inline styles -- inline code.
    fn open_literal_emphasis(&mut self, opening: &str, closing: &str) {
        let previous = self.resolved;
        self.push_emphasis_frame(opening, closing, previous);
    }

    fn push_emphasis_frame(&mut self, opening: &str, closing: &str, previous: InlineStyle) {
        if opening.is_empty() {
            return;
        }
        // Two adjacent inline elements with no whitespace between them would otherwise produce a
        // merged delimiter run (`*a***b**`), which re-parses as something else. Separate them the
        // way the source's own whitespace would have.
        if self.emphasis.is_empty()
            && self
                .sink()
                .chars()
                .next_back()
                .is_some_and(|last| matches!(last, '*' | '~' | '`' | '='))
        {
            self.pending_space = true;
        }
        self.emphasis.push(EmphasisFrame {
            opening: opening.to_owned(),
            closing: closing.to_owned(),
            written: false,
            previous,
        });
    }

    /// Emits every delimiter that is still waiting for content, outermost first.
    fn write_emphasis_openers(&mut self) {
        for index in 0..self.emphasis.len() {
            if self.emphasis[index].written {
                continue;
            }
            self.emphasis[index].written = true;
            let opening = self.emphasis[index].opening.clone();
            self.push_marker(&opening);
        }
    }

    /// Closes the innermost emphasis element. A frame that never received content is dropped, so an
    /// empty `<b></b>` cannot leave a stray delimiter pair behind.
    fn close_emphasis(&mut self) {
        let Some(frame) = self.emphasis.pop() else {
            return;
        };
        if frame.written {
            self.push_marker(&frame.closing);
        }
        self.resolved = frame.previous;
    }

    fn newline(&mut self) {
        self.pending_space = false;
        let sink = self.sink();
        if !sink.ends_with('\n') {
            sink.push('\n');
        }
    }

    /// Whether the text being read belongs to a block that asked for its whitespace to survive.
    fn preserves_whitespace(&self) -> bool {
        self.pre_depth > 0 || self.pre_style_depth > 0
    }

    /// The separator one block element contributes where the cursor stands.
    ///
    /// Inside preserved whitespace a block boundary is a *line* boundary, because that is what the
    /// payload meant: a `<div>` per line is how a `white-space: pre` source writes a code block.
    /// Treating it as a paragraph break is what put a blank line between every pair of JSON lines.
    fn block_boundary(&mut self) {
        if self.preserves_whitespace() {
            self.newline();
        } else {
            self.paragraph_break();
        }
    }

    fn paragraph_break(&mut self) {
        self.pending_space = false;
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
        self.pending_space = false;
        let prefix = self.list_continuation_prefix();
        let sink = self.sink();
        while sink.ends_with(' ') {
            sink.pop();
        }
        sink.push_str("  \n");
        sink.push_str(&prefix);
    }

    fn list_paragraph_break(&mut self) {
        self.pending_space = false;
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
        if self.preserves_whitespace() {
            // A code-ish block is pasted as itself. Escaping would double every backslash, and a
            // JSON or YAML payload is exactly the case where that is not a cosmetic difference.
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
            // A whitespace-only node carries the separation between two runs of text. Hold it back
            // rather than writing it here: if the next thing to be written is an emphasis
            // delimiter, the space has to stay outside it.
            if text.chars().next().is_some_and(char::is_whitespace) {
                self.pending_space = true;
            }
            return;
        }
        self.mark_list_item_content();
        let escaped = if self.code_depth > 0 {
            collapsed.replace('`', "\\`")
        } else {
            escape_markdown_text(&collapsed)
        };
        if text.chars().next().is_some_and(char::is_whitespace) {
            self.pending_space = true;
        }
        // The held-back space goes first, so an emphasis delimiter still waiting to be written is
        // emitted after it and ends up touching this text rather than the space.
        self.flush_pending_space();
        self.write_emphasis_openers();
        self.push_raw(&escaped);
        if text.chars().next_back().is_some_and(char::is_whitespace) {
            self.pending_space = true;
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
        // The style is read before the tag is interpreted: an element that asks for preserved
        // whitespace also changes how its *own* block boundary is written.
        let preserves = style_preserves_whitespace(attrs);
        if preserves {
            self.pre_style_depth += 1;
        }
        self.pre_style_stack.push(preserves);
        match name {
            "p" | "div" | "section" | "article" | "header" | "footer" => {
                if !self.list_item_content.is_empty() {
                    if self.current_list_item_has_content() {
                        if self.preserves_whitespace() {
                            self.newline();
                        } else {
                            self.list_paragraph_break();
                        }
                    }
                } else if !self.sink().trim().is_empty() {
                    self.block_boundary();
                }
            }
            "span" => {
                let style = inline_style_from_attrs(attrs);
                self.open_emphasis(style);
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
            "mark" => self.open_emphasis(InlineStyle::highlight()),
            "strong" | "b" => self.open_emphasis(InlineStyle::bold()),
            "em" | "i" => self.open_emphasis(InlineStyle::italic()),
            "del" | "s" | "strike" => self.open_emphasis(InlineStyle::strike()),
            "code" if self.pre_depth == 0 => {
                self.code_depth += 1;
                self.open_literal_emphasis("`", "`");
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
                // An emphasis that is already open around the anchor has to open *before* the
                // bracket, or its delimiter lands inside the link label and closes after the
                // destination -- `[**text](url)**`, which is not even valid Markdown. Obsidian
                // writes `**[text](url)**`, and so does this now. The held-back space is placed
                // first, so ` / <strong><a>text</a></strong>` keeps the space outside the
                // delimiter instead of starting the bold with it.
                self.flush_pending_space();
                self.write_emphasis_openers();
                self.push_raw("[");
                self.links.push(attr_value(attrs, "href"));
            }
            "img" => {
                let src = attr_value(attrs, "src").unwrap_or_default();
                let alt = attr_value(attrs, "alt").unwrap_or_default();
                if !src.is_empty() {
                    self.mark_list_item_content();
                    self.push_raw(&format!(
                        "![{}]({})",
                        escape_markdown_text(&alt),
                        escape_link_destination(&src)
                    ));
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
                    // The element's own boundary is read *before* its whitespace request is
                    // withdrawn: `<div style="white-space: pre">line</div>` closes on a line break,
                    // not on a paragraph break, and so does a plain `<div>` inside such a parent.
                    self.block_boundary();
                }
            }
            "span" => {
                // Only a span that contributed a delimiter owns a frame to pop.
                let style = self.inline_styles.pop();
                if style.is_some_and(|style| !style.is_plain()) {
                    self.close_emphasis();
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self.paragraph_break(),
            "mark" => self.close_emphasis(),
            "strong" | "b" => self.close_emphasis(),
            "em" | "i" => self.close_emphasis(),
            "del" | "s" | "strike" => self.close_emphasis(),
            "code" if self.pre_depth == 0 => {
                self.close_emphasis();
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
                    self.push_raw(&format!("]({})", escape_link_destination(&href)));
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
        // Withdrawn only after this element's own boundary was written, so the block that asked for
        // preserved whitespace also ends on a line break rather than on a paragraph break.
        if self.pre_style_stack.pop().unwrap_or(false) {
            self.pre_style_depth = self.pre_style_depth.saturating_sub(1);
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

/// Whether this element's own CSS asks the browser to preserve whitespace.
///
/// This is how every code-ish clipboard payload marks a block when it does not use `<pre>`: VS Code
/// publishes `<div style="…; white-space: pre;">` with one inner `<div>` per line, and the inner
/// divs carry no style of their own. Only the three values that actually keep spaces are recognised;
/// `pre-line` collapses runs of spaces and so is deliberately *not* one of them, and `normal` /
/// `nowrap` are the browser default this module already implements.
fn style_preserves_whitespace(attrs: &str) -> bool {
    let Some(style) = attr_value(attrs, "style") else {
        return false;
    };
    style.split(';').any(|declaration| {
        let Some((property, value)) = declaration.split_once(':') else {
            return false;
        };
        property.trim().eq_ignore_ascii_case("white-space")
            && matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "pre" | "pre-wrap" | "break-spaces"
            )
    })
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

/// Escapes a link destination so that its own parentheses cannot end the link early.
///
/// `[x](https://en.wikipedia.org/wiki/Godot_(game_engine))` is broken Markdown: the destination
/// ends at the first `)`, the second one is left as text, and the link goes to
/// `https://en.wikipedia.org/wiki/Godot_(game_engine`. Obsidian writes the parentheses escaped --
/// `Godot_\(game_engine\)` -- and that is the only difference between the two outputs for the
/// captured payload. Only the destination is escaped; parentheses in the link *label* are ordinary
/// text and stay as they are.
fn escape_link_destination(target: &str) -> String {
    let mut escaped = String::with_capacity(target.len());
    for ch in target.chars() {
        if matches!(ch, '(' | ')') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{html_to_markdown, markdown_replacement};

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
    fn identical_rich_text_falls_back_to_the_literal_clipboard() {
        // Plain text that also happens to sit on the clipboard as HTML must not be rewritten.
        assert_eq!(markdown_replacement("<p>just text</p>", "just text"), None);
        // Nor may a conversion that collapses to nothing replace what the user copied.
        assert_eq!(markdown_replacement("<p>   </p>", "just text"), None);
    }

    #[test]
    fn rich_text_that_adds_structure_becomes_markdown() {
        let converted = markdown_replacement("<h2>Title</h2><p>Body</p>", "Title\nBody")
            .expect("structured HTML must convert");
        assert!(converted.contains("## Title"), "{converted}");
        assert!(converted.contains("Body"), "{converted}");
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

/// Rich sources routinely carry whitespace inside the emphasis tag -- `<strong> word </strong>` is
/// what a browser emits when the selection starts one character early. Markdown only reads a
/// delimiter pair as emphasis while both delimiters touch the text, so `** word **` renders as
/// literal asterisks and leaves the reader unable to tell which end the bold was meant to cover.
/// These regressions pin the whitespace to the outside of the delimiters.
#[cfg(test)]
mod emphasis_whitespace_tests {
    use super::html_to_markdown;

    #[test]
    fn whitespace_on_both_sides_of_an_emphasis_run_lands_outside_the_delimiters() {
        assert_eq!(
            html_to_markdown("<p>This is <strong> bold </strong> text.</p>"),
            "This is **bold** text."
        );
    }

    #[test]
    fn leading_whitespace_inside_emphasis_stays_before_the_delimiter() {
        assert_eq!(html_to_markdown("<p>a <b> word</b> b</p>"), "a **word** b");
    }

    #[test]
    fn trailing_whitespace_inside_emphasis_stays_after_the_delimiter() {
        assert_eq!(html_to_markdown("<p>a<b>word </b>b</p>"), "a**word** b");
    }

    #[test]
    fn every_inline_emphasis_kind_hugs_its_text() {
        assert_eq!(html_to_markdown("<p><em> a </em></p>"), "*a*");
        assert_eq!(html_to_markdown("<p><del> a </del></p>"), "~~a~~");
        assert_eq!(html_to_markdown("<p><code> a </code></p>"), "`a`");
        assert_eq!(html_to_markdown("<p><mark> a </mark></p>"), "==a==");
    }

    #[test]
    fn inline_css_span_delimiters_hug_their_text() {
        let html = r#"<p><span style="font-weight: 700"> bold </span></p>"#;
        assert_eq!(html_to_markdown(html), "**bold**");
    }

    #[test]
    fn nested_emphasis_keeps_inner_whitespace_outside_the_inner_delimiter() {
        assert_eq!(
            html_to_markdown("<p><strong>bold <em> and italic </em></strong></p>"),
            "**bold *and italic***"
        );
    }

    #[test]
    fn emphasis_that_never_receives_content_leaves_no_stray_delimiters() {
        assert_eq!(html_to_markdown("<p>a<b></b>b</p>"), "ab");
    }
}

/// A code-ish payload does not use `<pre>`: it uses `white-space: pre` on a plain block and one
/// `<div>` per line. Reading only the `<pre>` tag collapsed the indentation and put a blank line
/// between every pair of lines, which is the reported paste bug of iteration 79 (item 9).
#[cfg(test)]
mod preserved_whitespace_tests {
    use super::{html_to_markdown, markdown_replacement};

    /// The exact shape VS Code puts on the clipboard, minus the colours.
    const VSCODE_JSON: &str = concat!(
        r#"<meta charset='utf-8'><div style="color: #d4d4d4; background-color: #1e1e1e; "#,
        r#"font-family: Menlo, Monaco, 'Courier New', monospace; white-space: pre;">"#,
        r#"<div>{</div><div>    <span style="color: #9cdcfe;">"name"</span>: "vault",</div>"#,
        r#"<div>    <span style="color: #9cdcfe;">"items"</span>: [</div>"#,
        r#"<div>        1,</div><div>        2</div><div>    ]</div><div>}</div></div>"#,
    );

    #[test]
    fn a_white_space_pre_block_keeps_its_indentation_and_its_line_count() {
        assert_eq!(
            html_to_markdown(VSCODE_JSON),
            "{\n    \"name\": \"vault\",\n    \"items\": [\n        1,\n        2\n    ]\n}"
        );
    }

    #[test]
    fn the_paste_path_offers_the_preserved_block_instead_of_the_collapsed_plain_text() {
        // What the clipboard's plain-text flavour says: the same lines, no indentation.
        let plain = "{\n\"name\": \"vault\",\n\"items\": [\n1,\n2\n]\n}";
        let converted = markdown_replacement(VSCODE_JSON, plain)
            .expect("a block with indentation must differ from the collapsed plain text");
        assert!(converted.contains("\n    \"name\""), "{converted}");
        assert!(!converted.contains("\n\n"), "{converted}");
    }

    #[test]
    fn the_inner_divs_may_carry_the_style_instead_of_the_outer_one() {
        // Every line carries the style itself, which is the shape a per-line publisher produces.
        // The depth is therefore raised and withdrawn once per line, and the boundary between two
        // of them has to stay a single newline: a plain `<div>` before a preserved one is still a
        // paragraph break, because two plain divs really are two paragraphs.
        let html = concat!(
            r#"<div><div style="white-space: pre">head</div>"#,
            r#"<div style="white-space: pre">  one</div>"#,
            r#"<div style="white-space: pre">    two</div></div>"#,
        );
        assert_eq!(html_to_markdown(html), "head\n  one\n    two");
    }

    #[test]
    fn a_pre_wrapped_block_is_treated_the_same_way() {
        let html = r#"<div style="white-space: pre-wrap"><div>a  b</div><div>c</div></div>"#;
        assert_eq!(html_to_markdown(html), "a  b\nc");
    }

    #[test]
    fn pre_line_is_not_preserved_because_it_collapses_spaces() {
        // `pre-line` keeps newlines but collapses runs of spaces, so the browser's own rendering of
        // this block is "a b" -- preserving it would invent indentation the reader never copied.
        let html = r#"<div style="white-space: pre-line">a     b</div>"#;
        assert_eq!(html_to_markdown(html), "a b");
    }

    #[test]
    fn a_plain_block_after_a_preserved_one_is_still_a_paragraph() {
        let html = concat!(
            r#"<div style="white-space: pre"><div>one</div><div>two</div></div>"#,
            "<p>After</p>",
        );
        assert_eq!(html_to_markdown(html), "one\ntwo\n\nAfter");
    }

    #[test]
    fn a_backslash_survives_inside_a_preserved_block() {
        // Doubling the backslash would corrupt the payload; a preserved block is pasted as itself.
        let html = r#"<div style="white-space: pre"><div>{"re": "\d+"}</div></div>"#;
        assert_eq!(html_to_markdown(html), "{\"re\": \"\\d+\"}");
    }

    #[test]
    fn a_preserved_block_still_honours_quotes_and_suppression() {
        let html = concat!(
            "<blockquote><div style=\"white-space: pre\">",
            "<div>quoted</div><script>alert(1)</script></div></blockquote>",
        );
        assert_eq!(html_to_markdown(html), "> quoted");
    }
}

/// The reader's own payload, in the shapes that broke.
///
/// `ins-obsidian.md`, `ins-ink.md` and `ins-sublime.md` in the repository root are the same rich
/// clipboard converted by Obsidian, by InkVault and by bare Sublime Text. Before this iteration the
/// InkVault file differed from Obsidian's in exactly three ways, all of them inline emphasis: bold
/// came out as `****`, a bold link came out as `[******label](url)******`, and a destination
/// containing parentheses was not escaped. Everything else -- lists, rules, the fenced block and its
/// indentation, the `[[1](url), [2](url)]` citation lists -- already matched.
#[cfg(test)]
mod obsidian_parity_tests {
    use super::html_to_markdown;

    /// What Google Docs, Chrome and several other editors publish for bold text: a `strong` wrapping
    /// a span that restates the weight. Two frames used to mean two delimiters.
    #[test]
    fn a_restated_bold_writes_one_delimiter() {
        let html = r#"<p><strong><span style="font-family: Arial; font-weight: 700">Bold once</span></strong></p>"#;
        assert_eq!(html_to_markdown(html), "**Bold once**");
    }

    #[test]
    fn a_restated_style_between_two_runs_collapses_instead_of_nesting() {
        let html = concat!(
            r#"<p><strong>a<span style="font-weight: 700">b</span>"#,
            r#"<strong>c</strong></span>d</strong></p>"#,
        );
        assert_eq!(html_to_markdown(html), "**abcd**");
    }

    /// The delimiter belongs outside the label, or the label swallows it and the line stops being
    /// valid Markdown at all.
    #[test]
    fn a_bold_link_opens_its_delimiter_before_the_bracket() {
        let html = r#"<p><span style="font-weight: 700"><a href="https://example.test/a">Godot AI</a></span> tail</p>"#;
        assert_eq!(
            html_to_markdown(html),
            "**[Godot AI](https://example.test/a)** tail"
        );
    }

    #[test]
    fn a_space_before_a_bold_link_stays_outside_the_delimiter() {
        let html = r#"<p>one / <span style="font-weight: 700"><a href="https://example.test/b">B</a></span></p>"#;
        assert_eq!(
            html_to_markdown(html),
            "one / **[B](https://example.test/b)**"
        );
    }

    /// A bold that opens *inside* the label stays inside it: the fix must not push every emphasis
    /// out of every link.
    #[test]
    fn emphasis_inside_a_link_label_stays_inside_it() {
        let html = r#"<p><a href="https://example.test/c"><strong>C</strong></a></p>"#;
        assert_eq!(html_to_markdown(html), "[**C**](https://example.test/c)");
    }

    /// `Godot_(game_engine)` ends the destination at the first `)`, so the link points somewhere
    /// else entirely and the rest of the URL becomes text. Obsidian escapes both parentheses.
    #[test]
    fn parentheses_in_a_link_destination_are_escaped() {
        let html =
            r#"<p><a href="https://en.wikipedia.org/wiki/Godot_(game_engine)">Godot</a></p>"#;
        assert_eq!(
            html_to_markdown(html),
            "[Godot](https://en.wikipedia.org/wiki/Godot_\\(game_engine\\))"
        );
    }

    #[test]
    fn parentheses_in_an_image_destination_are_escaped_too() {
        let html = r#"<p><img src="https://example.test/a_(b).png" alt="A"></p>"#;
        assert_eq!(
            html_to_markdown(html),
            "![A](https://example.test/a_\\(b\\).png)"
        );
    }

    /// The code block of the payload: two lines, one of them padded to align a diagram. The paste
    /// must neither lose that padding nor add a line.
    #[test]
    fn a_pre_block_keeps_its_padding_and_its_line_count() {
        let html = concat!(
            "<pre><code><span>[ A ] &lt;---&gt; [ B ]\n",
            "(Cursor / Claude Code)                (Godot AI)\n</span></code></pre>",
        );
        assert_eq!(
            html_to_markdown(html),
            "```\n[ A ] <---> [ B ]\n(Cursor / Claude Code)                (Godot AI)\n```"
        );
    }
}
