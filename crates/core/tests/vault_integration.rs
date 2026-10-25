use inkvault_core::{
    VaultRoot,
    vault::{VaultNodeKind, ensure_metadata, scan_vault},
};
use std::fs;

#[test]
fn first_open_creates_metadata_and_scanner_ignores_it() {
    let temp = tempfile::tempdir().expect("tempdir");
    fs::write(temp.path().join("a.md"), "# A").expect("write note");
    fs::write(temp.path().join("x.png"), b"not decoded by scanner").expect("write image");
    let root = VaultRoot::open(temp.path()).expect("vault");

    ensure_metadata(&root.native, "0.1.0").expect("metadata");
    let tree = scan_vault(&root, 1).expect("scan");

    assert!(
        tree.nodes
            .iter()
            .any(|n| matches!(n.kind, VaultNodeKind::Markdown))
    );
    assert!(
        tree.nodes
            .iter()
            .any(|n| matches!(n.kind, VaultNodeKind::Image(_)))
    );
    assert!(
        !tree
            .nodes
            .iter()
            .any(|n| n.relative_path.0.as_str().starts_with(".inkvault"))
    );
    assert!(temp.path().join(".inkvault/vault.json").is_file());
}

#[test]
fn metadata_is_not_required_to_read_notes() {
    let temp = tempfile::tempdir().expect("tempdir");
    fs::write(temp.path().join("note.md"), "portable source").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    ensure_metadata(&root.native, "0.1.0").expect("metadata");
    fs::remove_dir_all(temp.path().join(".inkvault")).expect("remove metadata");

    let tree = scan_vault(&root, 2).expect("scan without metadata");
    let note = tree
        .nodes
        .iter()
        .find(|node| matches!(node.kind, VaultNodeKind::Markdown))
        .expect("note remains discoverable");
    assert_eq!(note.name, "note.md");
    assert_eq!(
        fs::read_to_string(temp.path().join("note.md")).unwrap(),
        "portable source"
    );
}

#[test]
fn create_note_and_folder_are_immediately_visible_after_reconcile_scan() {
    use inkvault_core::vault::{create_folder, create_note, full_reconcile};

    let temp = tempfile::tempdir().expect("tempdir");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");

    let first_note = create_note(&root, None, "Untitled").expect("create note");
    let second_note = create_note(&root, None, "Untitled").expect("create second note");
    let folder = create_folder(&root, None, "New Folder").expect("create folder");
    assert_ne!(first_note, second_note, "new notes must get unique names");

    let (tree, deltas) = full_reconcile(&root, &baseline).expect("reconcile");
    assert!(tree.nodes.iter().any(|node| node.name == "Untitled.md"));
    assert!(tree.nodes.iter().any(|node| node.name == "Untitled 2.md"));
    assert!(
        tree.nodes
            .iter()
            .any(|node| node.name == "New Folder" && matches!(node.kind, VaultNodeKind::Folder))
    );
    assert!(
        deltas
            .iter()
            .any(|delta| matches!(delta, inkvault_core::vault::VaultDelta::Created(_)))
    );
    assert!(folder.is_dir());
}

/// Iteration 96, item 1: the created name is the caller's, so a localized base is the name on disk and
/// the collision rule appends its number to *that* base rather than to an English one.
///
/// This is the half a test of the app cannot pin: the app passes a translated string, and what the
/// filesystem ends up holding is this function's answer. The second note is the interesting one —
/// `Без названия 2.md` is only produced if the numbering reads the base it was given.
#[test]
fn create_note_numbers_a_localized_base_and_refuses_a_path_shaped_one() {
    use inkvault_core::vault::{create_folder, create_note};

    let temp = tempfile::tempdir().expect("tempdir");
    let root = VaultRoot::open(temp.path()).expect("vault");

    let first = create_note(&root, None, "Без названия").expect("first note");
    let second = create_note(&root, None, "Без названия").expect("second note");
    let folder = create_folder(&root, None, "Новая папка").expect("folder");
    assert_eq!(first.file_name().unwrap(), "Без названия.md");
    assert_eq!(second.file_name().unwrap(), "Без названия 2.md");
    assert_eq!(folder.file_name().unwrap(), "Новая папка");
    assert!(
        create_note(&root, None, "").is_err(),
        "a caller that hands over no name gets an error, not a file called `.md`"
    );
    assert!(
        create_note(&root, None, "a/b").is_err(),
        "a stem is a name; a path would escape the folder the reader chose"
    );
}

#[test]
fn create_note_uses_the_selected_folder_as_parent() {
    use inkvault_core::{
        VaultRelativePath,
        vault::{create_folder, create_note, full_reconcile},
    };

    let temp = tempfile::tempdir().expect("tempdir");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");

    create_folder(&root, None, "New Folder").expect("create folder");
    let (tree, _) = full_reconcile(&root, &baseline).expect("folder reconcile");
    let folder = tree
        .nodes
        .iter()
        .find(|node| node.name == "New Folder")
        .expect("folder in tree");
    let parent = VaultRelativePath(folder.relative_path.0.clone());

    let note = create_note(&root, Some(&parent), "Untitled").expect("create nested note");
    let expected = temp
        .path()
        .canonicalize()
        .expect("canonicalize temp")
        .join("New Folder")
        .join("Untitled.md");
    assert_eq!(note, expected);
    assert!(note.is_file());
}

#[test]
fn app_initiated_note_rename_preserves_file_identity_and_emits_rename_delta() {
    use inkvault_core::{
        VaultRelativePath,
        vault::{VaultDelta, full_reconcile_after_rename, rename},
    };

    let temp = tempfile::tempdir().expect("tempdir");
    fs::write(temp.path().join("before.md"), "body").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");
    let before = VaultRelativePath(camino::Utf8PathBuf::from("before.md"));
    let original_id = baseline.by_path(&before).expect("before node").id;

    let target = rename(&root, &before, "after").expect("rename note");
    let after = root.relative_utf8(&target).expect("after path");
    let (tree, deltas) =
        full_reconcile_after_rename(&root, &baseline, &before, &after).expect("reconcile rename");

    assert_eq!(tree.by_path(&after).expect("after node").id, original_id);
    assert!(deltas.iter().any(|delta| matches!(
        delta,
        VaultDelta::Renamed {
            file_id: Some(id),
            from,
            to,
        } if *id == original_id && from == &before && to == &after
    )));
    assert!(
        !deltas
            .iter()
            .any(|delta| matches!(delta, VaultDelta::Deleted { path, .. } if path == &before))
    );
}

#[test]
fn app_initiated_folder_rename_preserves_descendant_identities() {
    use inkvault_core::{
        VaultRelativePath,
        vault::{full_reconcile_after_rename, rename},
    };

    let temp = tempfile::tempdir().expect("tempdir");
    fs::create_dir(temp.path().join("before")).expect("folder");
    fs::write(temp.path().join("before/note.md"), "body").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");
    let before = VaultRelativePath(camino::Utf8PathBuf::from("before"));
    let old_note = VaultRelativePath(camino::Utf8PathBuf::from("before/note.md"));
    let folder_id = baseline.by_path(&before).expect("folder node").id;
    let note_id = baseline.by_path(&old_note).expect("note node").id;

    let target = rename(&root, &before, "after").expect("rename folder");
    let after = root.relative_utf8(&target).expect("after path");
    let new_note = VaultRelativePath(camino::Utf8PathBuf::from("after/note.md"));
    let (tree, _) =
        full_reconcile_after_rename(&root, &baseline, &before, &after).expect("reconcile rename");

    assert_eq!(tree.by_path(&after).expect("renamed folder").id, folder_id);
    assert_eq!(tree.by_path(&new_note).expect("renamed note").id, note_id);
    assert_eq!(
        tree.by_path(&new_note).expect("renamed note").parent,
        Some(folder_id)
    );
}

#[test]
fn app_initiated_note_move_preserves_file_identity_and_emits_rename_delta() {
    use inkvault_core::{
        VaultRelativePath,
        vault::{VaultDelta, full_reconcile_after_rename, move_to},
    };

    let temp = tempfile::tempdir().expect("tempdir");
    fs::create_dir(temp.path().join("archive")).expect("archive folder");
    fs::write(temp.path().join("before.md"), "body").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");
    let before = VaultRelativePath(camino::Utf8PathBuf::from("before.md"));
    let archive = VaultRelativePath(camino::Utf8PathBuf::from("archive"));
    let original_id = baseline.by_path(&before).expect("before node").id;

    let target = move_to(&root, &before, Some(&archive)).expect("move note");
    let after = root.relative_utf8(&target).expect("after path");
    let (tree, deltas) =
        full_reconcile_after_rename(&root, &baseline, &before, &after).expect("reconcile move");

    assert_eq!(tree.by_path(&after).expect("moved note").id, original_id);
    assert!(deltas.iter().any(|delta| matches!(
        delta,
        VaultDelta::Renamed {
            file_id: Some(id),
            from,
            to,
        } if *id == original_id && from == &before && to == &after
    )));
}

#[test]
fn app_initiated_folder_move_preserves_descendant_identities() {
    use inkvault_core::{
        VaultRelativePath,
        vault::{full_reconcile_after_rename, move_to},
    };

    let temp = tempfile::tempdir().expect("tempdir");
    fs::create_dir(temp.path().join("before")).expect("source folder");
    fs::create_dir(temp.path().join("archive")).expect("destination folder");
    fs::write(temp.path().join("before/note.md"), "body").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    let baseline = scan_vault(&root, 1).expect("baseline scan");
    let before = VaultRelativePath(camino::Utf8PathBuf::from("before"));
    let archive = VaultRelativePath(camino::Utf8PathBuf::from("archive"));
    let old_note = VaultRelativePath(camino::Utf8PathBuf::from("before/note.md"));
    let folder_id = baseline.by_path(&before).expect("folder node").id;
    let note_id = baseline.by_path(&old_note).expect("note node").id;

    let target = move_to(&root, &before, Some(&archive)).expect("move folder");
    let after = root.relative_utf8(&target).expect("after path");
    let new_note = VaultRelativePath(camino::Utf8PathBuf::from("archive/before/note.md"));
    let (tree, _) =
        full_reconcile_after_rename(&root, &baseline, &before, &after).expect("reconcile move");

    assert_eq!(tree.by_path(&after).expect("moved folder").id, folder_id);
    assert_eq!(tree.by_path(&new_note).expect("moved note").id, note_id);
    assert_eq!(
        tree.by_path(&new_note).expect("moved note").parent,
        Some(folder_id)
    );
}
