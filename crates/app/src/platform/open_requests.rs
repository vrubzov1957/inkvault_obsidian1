//! Process-global queue for "open this file" requests delivered by the operating system.
//!
//! Registering InkVault as a Markdown handler means the file arrives through the platform, not
//! through `argv`: macOS LaunchServices delivers `application:openURLs:`, Windows delivers a shell
//! open, and the Linux desktop delivers the same thing through the `.desktop` association. GPUI
//! surfaces all three as `App::on_open_urls`.
//!
//! That callback runs on the platform thread and is handed no `App` and no window, so it is not
//! allowed to touch application state. It can only deposit paths here, and the workspace pump
//! consumes them. Keeping the queue process-global rather than per-window is deliberate: an OS open
//! event names the *application*, and a second InkVault process is already refused by the vault
//! lock, so at most one live window may own a request at a time.

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

static PENDING_OPEN_REQUESTS: OnceLock<Mutex<VecDeque<PathBuf>>> = OnceLock::new();

fn queue() -> &'static Mutex<VecDeque<PathBuf>> {
    PENDING_OPEN_REQUESTS.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Deposit paths delivered by the platform callback. Never fails and never touches app state; a
/// duplicate request for a path that is already pending is dropped so a double delivery (some
/// launchers send both an open event and a reopen event) cannot import the same file twice.
pub fn queue_open_paths(paths: impl IntoIterator<Item = PathBuf>) {
    let Ok(mut queue) = queue().lock() else {
        return;
    };
    for path in paths {
        if !queue.contains(&path) {
            queue.push_back(path);
        }
    }
}

/// Take every pending request. Called from the workspace pump.
pub fn take_open_requests() -> Vec<PathBuf> {
    let Ok(mut queue) = queue().lock() else {
        return Vec::new();
    };
    queue.drain(..).collect()
}

/// Convert the strings GPUI hands back from `on_open_urls` into filesystem paths.
pub fn file_urls_to_paths(urls: impl IntoIterator<Item = String>) -> Vec<PathBuf> {
    urls.into_iter()
        .filter_map(|url| file_url_to_path(&url))
        .collect()
}

/// Convert one platform open value into a local path.
///
/// macOS passes `NSURL.absoluteString`, so the values are percent-encoded `file://` URLs; the other
/// platforms pass either the same URL form or a plain path. Both are accepted, and anything that
/// does not name a local file is dropped rather than guessed at — a remote authority such as
/// `file://fileserver/share/note.md` is not something this process can open, and silently rewriting
/// it into a local path would produce a confusing "file not found" much later.
pub(crate) fn file_url_to_path(url: &str) -> Option<PathBuf> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let Some(rest) = trimmed.strip_prefix("file://") else {
        // Already a plain path, Windows drive letters included. A URL for a scheme this application
        // does not handle is refused rather than turned into a nonsense relative path.
        return (!trimmed.contains("://")).then(|| PathBuf::from(trimmed));
    };
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = percent_decode(rest);
    if !decoded.starts_with('/') {
        // A non-empty authority that is not `localhost`: a remote share this process cannot open.
        return None;
    }
    // `file:///C:/Users/...` is the canonical Windows form of `C:\Users\...`; the leading slash is
    // part of the URL grammar, not of the path.
    let decoded = match decoded.strip_prefix('/') {
        Some(stripped) if is_windows_drive_prefix(stripped) => stripped.to_owned(),
        _ => decoded,
    };
    Some(PathBuf::from(decoded))
}

fn is_windows_drive_prefix(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(letter), Some(':'), Some('/' | '\\')) if letter.is_ascii_alphabetic()
    )
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            output.push(high * 16 + low);
            index += 3;
            continue;
        }
        output.push(byte);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{file_url_to_path, file_urls_to_paths, percent_decode};
    use std::path::PathBuf;

    #[test]
    fn file_urls_become_local_paths_and_plain_paths_pass_through() {
        assert_eq!(
            file_url_to_path("file:///Users/user/Notes/Inbox.md"),
            Some(PathBuf::from("/Users/user/Notes/Inbox.md"))
        );
        assert_eq!(
            file_url_to_path("file://localhost/Users/user/Notes.md"),
            Some(PathBuf::from("/Users/user/Notes.md"))
        );
        assert_eq!(
            file_url_to_path("/Users/user/Notes.md"),
            Some(PathBuf::from("/Users/user/Notes.md"))
        );
        // The canonical Windows form keeps its drive letter and loses the URL slash.
        assert_eq!(
            file_url_to_path("file:///C:/Users/user/Notes.md"),
            Some(PathBuf::from("C:/Users/user/Notes.md"))
        );
    }

    #[test]
    fn percent_encoded_file_urls_decode_to_real_paths() {
        assert_eq!(percent_decode("a%20b"), "a b");
        assert_eq!(percent_decode("%D0%9C%D0%B8%D1%80"), "Мир");
        // A stray percent that is not an escape stays literal instead of eating the next characters.
        assert_eq!(percent_decode("100%25"), "100%");
        assert_eq!(percent_decode("50%"), "50%");
        assert_eq!(
            file_url_to_path(
                "file:///Users/user/%D0%9C%D0%B8%D1%80/%D0%B7%D0%B0%D0%BC%D0%B5%D1%82%D0%BA%D0%B0.md"
            ),
            Some(PathBuf::from("/Users/user/Мир/заметка.md"))
        );
    }

    #[test]
    fn non_local_file_urls_and_empty_values_are_refused() {
        assert_eq!(file_url_to_path("file://fileserver/share/note.md"), None);
        assert_eq!(file_url_to_path("   "), None);
        assert_eq!(file_url_to_path(""), None);
        // A non-file scheme is not a path and must not be treated as one.
        assert_eq!(file_url_to_path("https://example.com/note.md"), None);
        assert!(file_urls_to_paths(Vec::new()).is_empty());
    }
}
