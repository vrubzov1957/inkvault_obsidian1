use super::worker::{FileStatus, GitHistoryEntry};

pub fn parse_porcelain_v2(bytes: &[u8]) -> FileStatus {
    let mut status = FileStatus::default();
    for field in bytes
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
    {
        match field.first().copied() {
            Some(b'?') => {
                status.changed = true;
                status.untracked = true;
            }
            Some(b'1' | b'2' | b'u') => status.changed = true,
            Some(b'!') => status.ignored = true,
            _ => {}
        }
    }
    status
}

pub fn parse_history(bytes: &[u8]) -> Result<Vec<GitHistoryEntry>, String> {
    let mut entries = Vec::new();
    for chunk in bytes.split(|byte| *byte == 0x1e).skip(1) {
        let mut fields = chunk.split(|byte| *byte == 0);
        let Some(header) = fields.next() else {
            continue;
        };
        let header = trim_ascii_whitespace(header);
        if header.is_empty() {
            continue;
        }
        let header = std::str::from_utf8(header)
            .map_err(|_| "Git history metadata is not valid UTF-8".to_owned())?;
        let mut header_fields = header.splitn(3, '\x1f');
        let oid = header_fields
            .next()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "Git history entry is missing an object id".to_owned())?;
        let committed_at = header_fields
            .next()
            .ok_or_else(|| "Git history entry is missing a timestamp".to_owned())?;
        let subject = header_fields.next().unwrap_or_default();

        let mut added = 0_u64;
        let mut deleted = 0_u64;
        let mut binary = false;
        for field in fields {
            let field = trim_ascii_whitespace(field);
            if field.is_empty() {
                continue;
            }
            let Some(first_tab) = field.iter().position(|byte| *byte == b'\t') else {
                continue;
            };
            let rest = &field[first_tab + 1..];
            let Some(second_tab_rel) = rest.iter().position(|byte| *byte == b'\t') else {
                continue;
            };
            let deleted_field = &rest[..second_tab_rel];
            let added_field = &field[..first_tab];
            if added_field == b"-" || deleted_field == b"-" {
                binary = true;
                continue;
            }
            if let Ok(value) = std::str::from_utf8(added_field)
                .unwrap_or_default()
                .parse::<u64>()
            {
                added = added.saturating_add(value);
            }
            if let Ok(value) = std::str::from_utf8(deleted_field)
                .unwrap_or_default()
                .parse::<u64>()
            {
                deleted = deleted.saturating_add(value);
            }
        }

        entries.push(GitHistoryEntry {
            oid: oid.to_owned(),
            committed_at: committed_at.to_owned(),
            subject: subject.to_owned(),
            added,
            deleted,
            binary,
        });
    }
    Ok(entries)
}

fn trim_ascii_whitespace(mut bytes: &[u8]) -> &[u8] {
    while bytes.first().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[1..];
    }
    while bytes.last().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_v2_detects_tracked_untracked_and_ignored_states() {
        assert!(!parse_porcelain_v2(b"").changed);
        let tracked = parse_porcelain_v2(b"1 .M N... 100644 100644 100644 a b note.md\0");
        assert!(tracked.changed);
        assert!(!tracked.untracked);
        let untracked = parse_porcelain_v2(b"? new note.md\0");
        assert!(untracked.changed);
        assert!(untracked.untracked);
        let ignored = parse_porcelain_v2(b"! cache.tmp\0");
        assert!(!ignored.changed);
        assert!(ignored.ignored);
    }

    #[test]
    fn history_parser_reads_metadata_and_numstat() {
        let bytes = b"\x1eabc123\x1f2026-09-04T10:11:12+03:00\x1fUpdate note\0\n3\t1\tnote.md\0\x1edef456\x1f2026-09-03T09:00:00+03:00\x1fInitial\0\n10\t0\tnote.md\0";
        let entries = parse_history(bytes).expect("history parses");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].oid, "abc123");
        assert_eq!(entries[0].added, 3);
        assert_eq!(entries[0].deleted, 1);
        assert_eq!(entries[1].added, 10);
    }
}
