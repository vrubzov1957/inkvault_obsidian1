//! The decision a file operation makes before it starts: may this gesture run, and which tombstones
//! must be dropped first?
//!
//! The decision used to live inside `WorkspaceWindow::begin_file_operation`, where it could only be
//! exercised by building a window. That made the two states it distinguishes — `Conflict` refuses,
//! `Missing` does not — untestable, and the second one was wrong for an entire release (iteration
//! 110, item 2): a note deleted in Finder left a `Missing` document that owned its path, so the next
//! file at that path could be neither renamed nor trashed, and the refusal named "unresolved note
//! state" for a note the reader had already deleted.
//!
//! Everything below is a pure function over the documents the operation touches. The window supplies
//! its two ambient facts (is this a mirror workspace, is another operation waiting) and the document
//! table; it performs the effects. The cases this answers are `F1`, `F2`, `F3` of
//! `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`.

use super::{DocumentId, FileOperationKind, SaveState, VaultRelativePath, path_is_within};

/// One document the operation's source path contains.
#[derive(Clone, Copy, Debug)]
pub(super) struct AffectedNote<'a> {
    pub document: DocumentId,
    pub path: &'a VaultRelativePath,
    pub state: &'a SaveState,
}

impl<'a> AffectedNote<'a> {
    pub(super) fn new(
        document: DocumentId,
        path: &'a VaultRelativePath,
        state: &'a SaveState,
    ) -> Self {
        Self {
            document,
            path,
            state,
        }
    }
}

/// Why a gesture did not start. Each variant is a state the reader can act on; a refusal that names
/// a state the reader cannot act on is the bug this module exists to prevent.
///
/// The sentences themselves live where they are shown
/// (`WorkspaceWindow::show_file_operation_refusal`), because `scripts/i18n_catalog.py` reads the
/// source for `tr("…")` literals and a table of keys here would be a second place for one message id
/// to live. What this module owns is the decision — including the fact that a conflict costs two
/// notices (what is wrong, and why the gesture stopped) while the other two cost one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileOperationRefusal {
    /// A mirror workspace derives filenames from identity, so only a move is allowed there.
    MirrorOwnsFilenames,
    /// The previous operation is still waiting for its saves to land.
    AnotherOperationPending,
    /// Two contents claim one path and the operation would have to pick a winner.
    ConflictedAffectedNote,
}

/// What the window must do next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FileOperationGate {
    /// The gesture may run.
    ///
    /// `affected` is every document under the source path — the window flushes their buffers before
    /// the operation starts. `tombstones` is the `Missing` subset: those documents are dropped first,
    /// so the gesture settles the path instead of inheriting a note that no longer exists. Both are
    /// sorted by id, so the answer is the same on every run — the document table is a `HashMap`.
    Proceed {
        affected: Vec<DocumentId>,
        tombstones: Vec<DocumentId>,
    },
    Refused(FileOperationRefusal),
}

/// Decide whether `kind` may start, given the documents the vault holds.
///
/// The order is the meaning: a mirror refusal and a busy window are ambient (they say nothing about
/// the documents), then a `Conflict` under the path refuses, and only then are tombstones collected.
/// A `Missing` document is collected rather than refused — that is the whole point of the split.
pub(super) fn file_operation_gate(
    kind: &FileOperationKind,
    mirror_workspace: bool,
    another_operation_pending: bool,
    documents: &[AffectedNote<'_>],
) -> FileOperationGate {
    if mirror_workspace && !matches!(kind, FileOperationKind::Move { .. }) {
        return FileOperationGate::Refused(FileOperationRefusal::MirrorOwnsFilenames);
    }
    if another_operation_pending {
        return FileOperationGate::Refused(FileOperationRefusal::AnotherOperationPending);
    }

    let source = kind.source();
    let mut affected = Vec::new();
    let mut tombstones = Vec::new();
    let mut conflicted = false;
    for note in documents
        .iter()
        .filter(|note| path_is_within(note.path, source))
    {
        affected.push(note.document);
        match note.state {
            SaveState::Conflict { .. } => conflicted = true,
            SaveState::Missing { .. } => tombstones.push(note.document),
            SaveState::Clean
            | SaveState::Dirty { .. }
            | SaveState::Saving { .. }
            | SaveState::Error { .. } => {}
        }
    }
    if conflicted {
        return FileOperationGate::Refused(FileOperationRefusal::ConflictedAffectedNote);
    }
    // `DocumentId` deliberately carries no `Ord` — a document id is an identity, not a rank. The
    // order is only here so the answer is stable across runs; sorting by the raw number is enough.
    affected.sort_unstable_by_key(|id| id.0);
    tombstones.sort_unstable_by_key(|id| id.0);
    FileOperationGate::Proceed {
        affected,
        tombstones,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::{Revision, save::ConflictObservation};

    fn path(text: &str) -> VaultRelativePath {
        VaultRelativePath(text.into())
    }

    fn conflicted() -> SaveState {
        SaveState::Conflict {
            local_revision: Revision(1),
            observed_disk: ConflictObservation {
                fingerprint: None,
                path: None,
                storage_version: None,
                message: String::new(),
            },
        }
    }

    fn missing(dirty: bool) -> SaveState {
        SaveState::Missing {
            local_revision: Revision(1),
            dirty,
        }
    }

    fn rename(from: &str) -> FileOperationKind {
        FileOperationKind::Rename {
            from: path(from),
            new_stem: "renamed".to_owned(),
            note: None,
        }
    }

    fn trash(from: &str) -> FileOperationKind {
        FileOperationKind::Trash {
            from: path(from),
            affected_files: Vec::new(),
            history: true,
        }
    }

    fn gate_of(kind: &FileOperationKind, documents: &[AffectedNote<'_>]) -> FileOperationGate {
        file_operation_gate(kind, false, false, documents)
    }

    fn tombstones(gate: FileOperationGate) -> Vec<DocumentId> {
        match gate {
            FileOperationGate::Proceed { tombstones, .. } => tombstones,
            other => panic!("expected a proceed, got {other:?}"),
        }
    }

    fn proceed(affected: &[u64], tombstones: &[u64]) -> FileOperationGate {
        FileOperationGate::Proceed {
            affected: affected.iter().copied().map(DocumentId).collect(),
            tombstones: tombstones.iter().copied().map(DocumentId).collect(),
        }
    }

    #[test]
    fn a_conflicted_note_under_the_path_refuses_the_gesture() {
        let note_path = path("note.md");
        let state = conflicted();
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(
            gate_of(&rename("note.md"), &documents),
            FileOperationGate::Refused(FileOperationRefusal::ConflictedAffectedNote)
        );
    }

    #[test]
    fn a_missing_note_under_the_path_never_refuses_the_gesture() {
        let note_path = path("note.md");
        let state = missing(true);
        let documents = [AffectedNote::new(DocumentId(7), &note_path, &state)];
        assert_eq!(gate_of(&trash("note.md"), &documents), proceed(&[7], &[7]));
    }

    #[test]
    fn a_conflicted_note_outside_the_path_blocks_nothing() {
        let inside = path("folder/note.md");
        let outside = path("elsewhere.md");
        let inside_state = SaveState::Clean;
        let outside_state = conflicted();
        let documents = [
            AffectedNote::new(DocumentId(1), &inside, &inside_state),
            AffectedNote::new(DocumentId(2), &outside, &outside_state),
        ];
        assert_eq!(gate_of(&trash("folder"), &documents), proceed(&[1], &[]));
    }

    #[test]
    fn a_missing_note_outside_the_path_is_not_collected() {
        let inside = path("folder/note.md");
        let outside = path("elsewhere.md");
        let inside_state = SaveState::Clean;
        let outside_state = missing(false);
        let documents = [
            AffectedNote::new(DocumentId(1), &inside, &inside_state),
            AffectedNote::new(DocumentId(2), &outside, &outside_state),
        ];
        assert_eq!(
            tombstones(gate_of(&trash("folder"), &documents)),
            Vec::<DocumentId>::new()
        );
    }

    #[test]
    fn a_conflict_wins_over_a_tombstone_beside_it() {
        // Both states under one path: the reader must resolve the conflict first, because the
        // tombstone's drop would write a buffer into the trash and the conflict's resolution may
        // still rewrite the same file.
        let conflicted_path = path("folder/a.md");
        let missing_path = path("folder/b.md");
        let conflicted_state = conflicted();
        let missing_state = missing(true);
        let documents = [
            AffectedNote::new(DocumentId(1), &conflicted_path, &conflicted_state),
            AffectedNote::new(DocumentId(2), &missing_path, &missing_state),
        ];
        assert_eq!(
            gate_of(&trash("folder"), &documents),
            FileOperationGate::Refused(FileOperationRefusal::ConflictedAffectedNote)
        );
    }

    #[test]
    fn every_tombstone_under_the_path_is_collected_in_id_order() {
        let a = path("folder/a.md");
        let b = path("folder/b.md");
        let c = path("folder/nested/c.md");
        let a_state = missing(false);
        let b_state = missing(true);
        let c_state = missing(false);
        let documents = [
            AffectedNote::new(DocumentId(9), &b, &b_state),
            AffectedNote::new(DocumentId(4), &c, &c_state),
            AffectedNote::new(DocumentId(2), &a, &a_state),
        ];
        assert_eq!(
            tombstones(gate_of(&trash("folder"), &documents)),
            vec![DocumentId(2), DocumentId(4), DocumentId(9)]
        );
    }

    #[test]
    fn a_dirty_note_does_not_refuse_it_only_waits_for_its_save() {
        let note_path = path("note.md");
        let state = SaveState::Dirty {
            revision: Revision(2),
        };
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(gate_of(&rename("note.md"), &documents), proceed(&[1], &[]));
    }

    #[test]
    fn a_failed_save_does_not_refuse_the_gesture() {
        let note_path = path("note.md");
        let state = SaveState::Error {
            local_revision: Revision(3),
            error: inkvault_core::save::SaveFailure::Io("disk full".to_owned()),
        };
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(gate_of(&rename("note.md"), &documents), proceed(&[1], &[]));
    }

    #[test]
    fn a_mirror_workspace_refuses_a_rename_but_allows_a_move() {
        let note_path = path("note.md");
        let state = SaveState::Clean;
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(
            file_operation_gate(&rename("note.md"), true, false, &documents),
            FileOperationGate::Refused(FileOperationRefusal::MirrorOwnsFilenames)
        );
        let move_kind = FileOperationKind::Move {
            from: path("note.md"),
            destination: Some(path("folder/note.md")),
        };
        assert_eq!(
            file_operation_gate(&move_kind, true, false, &documents),
            proceed(&[1], &[])
        );
    }

    #[test]
    fn a_waiting_operation_refuses_the_next_one() {
        let note_path = path("note.md");
        let state = SaveState::Clean;
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(
            file_operation_gate(&rename("note.md"), false, true, &documents),
            FileOperationGate::Refused(FileOperationRefusal::AnotherOperationPending)
        );
    }

    #[test]
    fn the_ambient_refusals_come_before_the_document_states() {
        // A mirror workspace that also holds a conflict answers "mirror", because the mirror refusal
        // is about the gesture, not about the notes; the reader fixes the gesture, not the note.
        let note_path = path("note.md");
        let state = conflicted();
        let documents = [AffectedNote::new(DocumentId(1), &note_path, &state)];
        assert_eq!(
            file_operation_gate(&trash("note.md"), true, false, &documents),
            FileOperationGate::Refused(FileOperationRefusal::MirrorOwnsFilenames)
        );
    }
}
