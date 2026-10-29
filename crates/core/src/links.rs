use crate::{
    FileId, SourceOffset, VaultRelativePath,
    markdown::wikilink::scan_wikilinks,
    vault::{VaultNodeKind, VaultTreeSnapshot},
};
use regex::Regex;
use std::{ops::Range, sync::OnceLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkResolution {
    Resolved(FileId),
    Ambiguous(Vec<FileId>),
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InternalLink {
    pub source_range: Range<SourceOffset>,
    pub target: String,
}

/// Return an internal Markdown/wikilink containing `offset`.
///
/// This intentionally recognizes only the MVP link forms rendered by the display map. External
/// schemes and same-note `#fragment` links are excluded because navigation here is vault-file
/// navigation rather than browser launching or heading scrolling. [`external_link_at`] is the
/// complement for the browser case.
#[must_use]
pub fn internal_link_at(source: &str, offset: SourceOffset) -> Option<InternalLink> {
    if let Some(link) = scan_wikilinks(source)
        .into_iter()
        .find(|link| offset.0 >= link.source_range.start.0 && offset.0 < link.source_range.end.0)
    {
        return Some(InternalLink {
            source_range: link.source_range,
            target: link.target,
        });
    }

    let (target, source_range) = markdown_destination_at(source, offset)?;
    is_internal_target(&target).then_some(InternalLink {
        source_range,
        target,
    })
}

/// Return the internal link a **click** would follow at `offset`, if there is one.
///
/// [`internal_link_at`] answers "is this offset inside a wikilink or a Markdown link", which includes
/// an **embed**: `![[picture.png]]` is a link in the file's syntax but not a thing a click can go to —
/// it draws a file, and following it would end in "target not found" for a picture. Both the pointer's
/// hand and `open_link_at` ask *this*, so the affordance and the action cannot disagree about what a
/// link is (iteration 98, item 2).
#[must_use]
pub fn openable_link_at(source: &str, offset: SourceOffset) -> Option<InternalLink> {
    let link = internal_link_at(source, offset)?;
    let start = link.source_range.start.0.min(source.len());
    // `[[#heading]]` is a wikilink by syntax and an anchor by meaning: its target is a place in this
    // note, not a file, so [`resolve_wikilink`] would answer "missing". [`anchor_link_at`] owns it.
    if link.target.trim_start().starts_with('#') {
        return None;
    }
    (!source[start..].starts_with("![[")).then_some(link)
}

/// Return an absolute URL in a Markdown link containing `offset`, if there is one.
///
/// The complement of [`internal_link_at`]: same link forms, but only the destinations that name a
/// scheme the operating system's link handler can open. A vault path is not a URL, and a
/// `#fragment` addresses a heading in this note, so neither is returned here. The fragment's own
/// complement is [`anchor_link_at`].
#[must_use]
pub fn external_link_at(source: &str, offset: SourceOffset) -> Option<String> {
    let (target, _) = markdown_destination_at(source, offset)?;
    is_external_target(&target).then_some(target)
}

/// A same-note heading anchor: `[text](#heading)` or `[[#heading]]`.
///
/// Kept apart from [`InternalLink`] because it is a different question with a different answer: a
/// vault link names a **file**, an anchor names a **place inside this one**. Folding them together
/// would make `resolve_wikilink` answer "missing" for `#heading` (there is no file called that) and
/// would make the pointer's hand promise a file navigation that never happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorLink {
    pub source_range: Range<SourceOffset>,
    /// The fragment without its leading `#`, percent-decoded.
    pub fragment: String,
}

/// Return the same-note anchor a **click** would follow at `offset`, if there is one.
///
/// Both forms Obsidian writes are accepted: `[Часть 4](#часть-4-…)` and `[[#Часть 4]]`. The
/// fragment is percent-decoded because a heading with a space or a Cyrillic letter is usually
/// written encoded by every editor that copies a link.
#[must_use]
pub fn anchor_link_at(source: &str, offset: SourceOffset) -> Option<AnchorLink> {
    if let Some(link) = scan_wikilinks(source)
        .into_iter()
        .find(|link| offset.0 >= link.source_range.start.0 && offset.0 < link.source_range.end.0)
    {
        let fragment = link.target.strip_prefix('#')?;
        return Some(AnchorLink {
            source_range: link.source_range,
            fragment: percent_decode(fragment),
        });
    }
    let (target, source_range) = markdown_destination_at(source, offset)?;
    let fragment = target.strip_prefix('#')?;
    Some(AnchorLink {
        source_range,
        fragment: percent_decode(fragment),
    })
}

/// The anchor Obsidian and GitHub give a heading.
///
/// One rule, written once, because the link and the heading have to agree: lowercase, drop
/// everything that is not a letter, a digit, a space or a hyphen, then turn every space into a
/// hyphen. `# Часть 4. Мягкие тела и физика уровня BeamNG` therefore answers
/// `часть-4-мягкие-тела-и-физика-уровня-beamng` — the exact anchor the reader's note links to.
///
/// This is GitHub's slug rule, which is what Obsidian applies to a Markdown-style `[…](#…)` link.
/// It is deliberately not Obsidian's *wikilink* rule, which keeps the heading's text verbatim; a
/// wikilink is matched against the heading text directly by [`heading_offset_for_anchor`], so both
/// spellings find the same heading.
#[must_use]
pub fn heading_anchor(text: &str) -> String {
    let mut anchor = String::with_capacity(text.len());
    for character in text.trim().to_lowercase().chars() {
        if character.is_alphanumeric() || character == '-' {
            anchor.push(character);
        } else if character.is_whitespace() {
            anchor.push('-');
        }
    }
    anchor
}

/// The source byte a heading anchor names, if this note has that heading.
///
/// Only ATX headings (`#`, `##`, …) are headings for this purpose; a setext underline is not
/// produced by any editor this project targets, and treating a `---` under a paragraph as a heading
/// would also make it a thematic rule and a table delimiter. Fenced code is skipped, because a `#`
/// inside a fence is a comment and not a heading.
///
/// A fragment matches when it equals the heading's [`heading_anchor`], or the heading's own text
/// with its whitespace collapsed — the second spelling is what a wikilink carries, and accepting it
/// costs one comparison. Two headings with the same anchor resolve to the first, which is what a
/// browser does; GitHub's `-1` disambiguation is not reproduced and is named in the iteration report.
#[must_use]
pub fn heading_offset_for_anchor(source: &str, fragment: &str) -> Option<SourceOffset> {
    let wanted = fragment.trim();
    if wanted.is_empty() {
        return None;
    }
    let wanted_anchor = heading_anchor(wanted);
    let wanted_text = collapse_whitespace(wanted).to_lowercase();
    let mut fenced = false;
    let mut line_start = 0usize;
    for line in source.split_inclusive('\n') {
        let text = line.trim_end_matches(['\n', '\r']);
        let trimmed = text.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced
            && let Some(heading) = atx_heading_text(trimmed)
            && (heading_anchor(heading) == wanted_anchor
                || collapse_whitespace(heading).to_lowercase() == wanted_text)
        {
            return Some(SourceOffset(line_start));
        }
        line_start += line.len();
    }
    None
}

/// The text of an ATX heading line, without its `#` run and its closing `#` run.
fn atx_heading_text(line: &str) -> Option<&str> {
    let hashes = line
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &line[hashes..];
    // `#Heading` is a heading in CommonMark; `#tag` in Obsidian is a tag, and both cannot be true.
    // A space (or the end of the line) is required, which is what keeps `#tag` out of the outline
    // and out of the anchor space.
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let body = rest.trim();
    Some(body.trim_end_matches('#').trim_end())
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Decode `%XX` escapes, byte by byte, so a UTF-8 sequence survives.
///
/// A malformed escape is kept verbatim rather than dropped: `#100%` must not lose its percent sign,
/// and a fragment that decodes to invalid UTF-8 falls back to a lossy read rather than vanishing.
fn percent_decode(text: &str) -> String {
    if !text.contains('%') {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            out.push(high * 16 + low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// The `[text](destination)` link containing `offset`, as its normalized destination and the byte
/// range of the whole syntax.
fn markdown_destination_at(
    source: &str,
    offset: SourceOffset,
) -> Option<(String, Range<SourceOffset>)> {
    static MARKDOWN_LINK: OnceLock<Regex> = OnceLock::new();
    let re = MARKDOWN_LINK.get_or_init(|| {
        Regex::new(r"(?m)(^|[^!])\[([^\]\n]*)\]\(([^)\n]+)\)").expect("markdown link regex")
    });
    re.captures_iter(source).find_map(|capture| {
        let whole = capture.get(0)?;
        let prefix = capture.get(1)?;
        let syntax_start = whole.start() + prefix.as_str().len();
        let syntax_end = whole.end();
        if offset.0 < syntax_start || offset.0 >= syntax_end {
            return None;
        }
        let raw_target = capture.get(3)?.as_str().trim();
        let target = normalize_markdown_destination(raw_target)?;
        Some((target, SourceOffset(syntax_start)..SourceOffset(syntax_end)))
    })
}

fn normalize_markdown_destination(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let destination = if let Some(rest) = raw.strip_prefix('<') {
        rest.split_once('>')?.0
    } else {
        // MVP accepts the common `path.md "optional title"` form without trying to become a
        // second CommonMark parser. The syntax worker remains authoritative for presentation.
        raw.split_ascii_whitespace().next()?
    };
    let destination = destination.replace("%20", " ");
    (!destination.is_empty()).then_some(destination)
}

fn is_internal_target(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    !target.starts_with('#')
        && !lower.starts_with("http://")
        && !lower.starts_with("https://")
        && !lower.starts_with("mailto:")
        && !lower.starts_with("file:")
        && !lower.starts_with("obsidian:")
        && !lower.starts_with("data:")
        && !lower.starts_with("javascript:")
}

/// Whether a destination names a scheme the system link handler may be asked to open.
///
/// Deliberately a positive list, not "anything that is not internal". Handing an arbitrary string
/// to a launcher is how a `javascript:`, `data:` or `file:` destination becomes an execution or
/// disclosure primitive; a scheme this function does not name is simply not opened.
fn is_external_target(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

#[must_use]
pub fn resolve_wikilink(
    tree: &VaultTreeSnapshot,
    current: &VaultRelativePath,
    raw_target: &str,
) -> LinkResolution {
    let target = raw_target
        .split(['#', '^'])
        .next()
        .unwrap_or(raw_target)
        .trim();
    if target.is_empty() {
        return LinkResolution::Missing;
    }
    let normalized = target.strip_suffix(".md").unwrap_or(target);

    // Prefer a path relative to the current note (or vault root for `/foo`). This matters even
    // for `[[Note]]`: two folders can contain the same stem, while a sibling should resolve
    // deterministically before falling back to global stem matching.
    if let Some(path) = relative_markdown_path(current, normalized)
        && let Some(node) = tree
            .nodes
            .iter()
            .find(|n| matches!(n.kind, VaultNodeKind::Markdown) && n.relative_path.0 == path)
    {
        return LinkResolution::Resolved(node.id);
    }

    // Then as an explicit path from the **vault root**, which is the other way Obsidian accepts a
    // path: `[[a/b/Note]]` names `a/b/Note.md` whether or not the note sits beside it. Only a
    // multi-segment target is tried here: a bare name has no folder to walk, and letting the root
    // answer for it would let a root-level `Note.md` shadow the global stem match below, which is
    // the behaviour bare names have always had. A leading `/` is already the root form the branch
    // above understands, and a `..` segment is a relative path by definition, so both are left to it.
    if normalized.contains('/')
        && !normalized.starts_with('/')
        && !normalized.split('/').any(|part| part == "..")
    {
        let mut path = camino::Utf8PathBuf::new();
        for part in normalized.split('/').filter(|part| !part.is_empty()) {
            path.push(part);
        }
        if path.extension().is_none() {
            path.set_extension("md");
        }
        if let Some(node) = tree
            .nodes
            .iter()
            .find(|n| matches!(n.kind, VaultNodeKind::Markdown) && n.relative_path.0 == path)
        {
            return LinkResolution::Resolved(node.id);
        }
    }

    let mut matches = tree
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, VaultNodeKind::Markdown))
        .filter(|node| {
            node.relative_path
                .0
                .file_stem()
                .is_some_and(|stem| stem == normalized)
        })
        .map(|node| node.id)
        .collect::<Vec<_>>();
    matches.sort_by_key(|id| id.0);
    match matches.len() {
        0 => LinkResolution::Missing,
        1 => LinkResolution::Resolved(matches[0]),
        _ => LinkResolution::Ambiguous(matches),
    }
}

fn relative_markdown_path(
    current: &VaultRelativePath,
    target: &str,
) -> Option<camino::Utf8PathBuf> {
    let absolute = target.starts_with('/');
    let mut parts = if absolute {
        Vec::<String>::new()
    } else {
        current
            .0
            .parent()
            .map(|parent| {
                parent
                    .as_str()
                    .split('/')
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    for component in target.trim_start_matches('/').split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            value => parts.push(value.to_owned()),
        }
    }
    if parts.is_empty() {
        return None;
    }
    let mut path = camino::Utf8PathBuf::new();
    for part in parts {
        path.push(part);
    }
    if path.extension().is_none() {
        path.set_extension("md");
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::{VaultNode, VaultNodeFlags};
    use std::sync::Arc;

    fn node(id: u64, path: &str) -> VaultNode {
        VaultNode {
            id: FileId(id),
            parent: None,
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            relative_path: VaultRelativePath(path.into()),
            kind: VaultNodeKind::Markdown,
            flags: VaultNodeFlags::None,
            created: None,
            modified: None,
            size: 0,
        }
    }

    fn tree(paths: &[&str]) -> VaultTreeSnapshot {
        VaultTreeSnapshot {
            version: 0,
            nodes: paths
                .iter()
                .enumerate()
                .map(|(index, path)| node(index as u64 + 1, path))
                .collect::<Vec<_>>()
                .into(),
            root_children: Arc::from(Vec::<FileId>::new()),
            unsupported: Arc::from(Vec::new()),
        }
    }

    /// The reader's own pair, verbatim (iteration 103, item 2): the note links to
    /// `#часть-4-мягкие-тела-и-физика-уровня-beamng` and the heading is
    /// `# Часть 4. Мягкие тела и физика уровня BeamNG`. Before this iteration nothing happened at
    /// all: `is_internal_target` rejected `#` and `is_external_target` needs a scheme, so the click
    /// found no destination.
    #[test]
    fn the_readers_anchor_link_finds_its_heading() {
        let source = concat!(
            "# Введение\n\n",
            "Текст.\n\n",
            "- [Часть 4. Мягкие тела и физика уровня BeamNG]",
            "(#часть-4-мягкие-тела-и-физика-уровня-beamng)\n\n",
            "## Мелочь\n\n",
            "# Часть 4. Мягкие тела и физика уровня BeamNG\n\n",
            "Тело главы.\n",
        );
        assert_eq!(
            heading_anchor("Часть 4. Мягкие тела и физика уровня BeamNG"),
            "часть-4-мягкие-тела-и-физика-уровня-beamng"
        );
        let heading_line = source
            .find("# Часть 4.")
            .expect("the heading is in the fixture");
        assert_eq!(
            heading_offset_for_anchor(source, "часть-4-мягкие-тела-и-физика-уровня-beamng"),
            Some(SourceOffset(heading_line)),
            "the anchor names the heading's own line"
        );

        // And the click is a click: the byte inside the link's syntax answers with that fragment.
        let inside = source.find("Часть 4. Мягкие").expect("the link text") + 3;
        let anchor = anchor_link_at(source, SourceOffset(inside)).expect("an anchor link");
        assert_eq!(
            anchor.fragment,
            "часть-4-мягкие-тела-и-физика-уровня-beamng"
        );
        assert_eq!(
            heading_offset_for_anchor(source, &anchor.fragment),
            Some(SourceOffset(heading_line))
        );

        // The pointer's hand and the click have to agree, so neither the vault-link question nor
        // the URL question may claim an anchor, and `anchor_link_at` is the one that answers.
        assert!(openable_link_at(source, SourceOffset(inside)).is_none());
        assert!(external_link_at(source, SourceOffset(inside)).is_none());
    }

    /// The two other spellings a note may carry: a percent-encoded fragment, and Obsidian's
    /// wikilink form.
    #[test]
    fn an_anchor_is_found_encoded_and_as_a_wikilink() {
        let source = "# Часть 4\n\n[link](#%D0%A7%D0%B0%D1%81%D1%82%D1%8C%204)\n";
        let inside = source.find("link").expect("the link text");
        let anchor = anchor_link_at(source, SourceOffset(inside)).expect("an anchor link");
        assert_eq!(
            anchor.fragment, "Часть 4",
            "a percent-encoded UTF-8 fragment decodes to the heading's own text"
        );
        assert_eq!(
            heading_offset_for_anchor(source, &anchor.fragment),
            Some(SourceOffset(0))
        );

        let wiki = "## A heading\n\nSee [[#A heading]].\n";
        let inside = wiki.find("[[#").expect("the wikilink") + 3;
        assert_eq!(
            anchor_link_at(wiki, SourceOffset(inside)).map(|anchor| anchor.fragment),
            Some("A heading".to_owned())
        );
        assert!(
            openable_link_at(wiki, SourceOffset(inside)).is_none(),
            "a same-note anchor is not a vault file link"
        );
    }

    /// A `#` that is not a heading must not become an anchor target: a tag, a fence, and a setext
    /// underline are all things a naive line scan would mistake for one.
    #[test]
    fn a_heading_anchor_ignores_tags_fences_and_underlines() {
        let source = "#tag here\n\n```sh\n# not a heading\n```\n\nTitle\n---\n";
        assert_eq!(heading_offset_for_anchor(source, "tag-here"), None);
        assert_eq!(heading_offset_for_anchor(source, "not-a-heading"), None);
        assert_eq!(heading_offset_for_anchor(source, "title"), None);
        // A heading whose text repeats resolves to the first, like a browser.
        let repeated = "# Same\n\n# Same\n";
        assert_eq!(
            heading_offset_for_anchor(repeated, "same"),
            Some(SourceOffset(0))
        );
        // Nothing to look for is nothing found.
        assert_eq!(heading_offset_for_anchor("# A\n", "   "), None);
    }

    /// A wikilink resolves both ways Obsidian accepts a path (iteration 98, item 2 follow-up):
    /// relative to the note, and from the vault root. The note-relative form must win when both
    /// could match, so a sibling is never shadowed by a same-stem file elsewhere.
    #[test]
    fn a_wikilink_resolves_from_the_note_and_from_the_vault_root() {
        let tree = tree(&["a/b/Note.md", "c/d.md", "d.md"]);
        let current = VaultRelativePath("c/x.md".into());
        assert_eq!(
            resolve_wikilink(&tree, &current, "a/b/Note"),
            LinkResolution::Resolved(FileId(1)),
            "a root-relative path names the file from anywhere"
        );
        assert_eq!(
            resolve_wikilink(&tree, &current, "../a/b/Note"),
            LinkResolution::Resolved(FileId(1)),
            "a note-relative path still works"
        );
        assert_eq!(
            resolve_wikilink(&tree, &current, "Note"),
            LinkResolution::Resolved(FileId(1)),
            "a bare name still resolves globally"
        );
        assert_eq!(
            resolve_wikilink(&tree, &current, "d"),
            LinkResolution::Resolved(FileId(2)),
            "a sibling wins over a same-stem file at the root"
        );
        // A bare name is answered by the note's folder and then by the global stem match — never by
        // the vault-root branch, which exists for a path that names a folder. From `a/b/` neither
        // `c/d.md` nor `d.md` is a sibling, so the honest answer is "which one?" rather than a
        // silent preference for the file at the root.
        let elsewhere = VaultRelativePath("a/b/x.md".into());
        assert_eq!(
            resolve_wikilink(&tree, &elsewhere, "d"),
            LinkResolution::Ambiguous(vec![FileId(2), FileId(3)]),
            "a bare name never becomes a root path, so both stems are still offered"
        );
    }
}
