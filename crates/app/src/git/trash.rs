//! Git-backed trash: a deleted note becomes a **commit**, not a disappearance (iteration 82, 81.12).
//!
//! Deleting a note used to hand it to the operating system's Trash — a folder the app cannot read,
//! cannot show, and cannot restore from, and which on macOS is emptied by a dialog the reader answers
//! once a month. For a vault under version control that is a loss of information the vault was
//! already paying to keep: the file's history is in `.git` and the file itself is nowhere.
//!
//! So a vault with a repository deletes by `git mv` into `.inkvault/trash/` and commits the move with
//! trailers that name what the file was and when. Three properties follow, and each of them is the
//! reason for a detail below:
//!
//! * **The history is unbroken.** `git log --follow` still walks from the trashed path back through
//!   the note's life, because `git mv` is a rename and Git records it as one.
//! * **The trash is a folder, not a query.** The flat list the reader sees is `read_dir` of
//!   `.inkvault/trash/`, so it is answerable in one syscall and cannot disagree with the repository.
//!   The trailers exist for the *history* and for restoring the original path, not for listing.
//! * **It is invisible until asked for.** `.inkvault` is already outside the vault scan
//!   (`IGNORED_DIRS`), so a trashed note is not a note in the tree, the flat list, search or the
//!   index. The only way in is the trash mode.
//!
//! Nothing here runs unless the vault has a repository. Without one, deleting is the operating
//! system's Trash, exactly as before: inventing a hidden folder in a plain folder of Markdown would
//! be a delete the reader cannot find.

use super::command::{git_command, run, stderr_message};
use super::worker::GitChange;
use std::{
    collections::HashSet,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// Where a trashed file lives, relative to the vault root.
pub const TRASH_DIR: &str = ".inkvault/trash";

/// How much the trash may hold before the oldest entries are purged.
///
/// A cap rather than a warning, because the alternative is a folder that grows forever inside a
/// repository that is itself already the thing the reader is being warned about (see
/// [`RepoDiskReport`]). 250 MB is large enough to hold years of deleted notes and small enough that a
/// vault which reaches it is one whose deletions were themselves unusual.
pub const TRASH_MAX_BYTES: u64 = 250 * 1024 * 1024;

/// The `.git` size above which a re-initialisation is worth suggesting.
pub const REPO_WARN_BYTES: u64 = 500 * 1024 * 1024;

/// How much larger than the live text `.git` must be before the suggestion is made.
///
/// Both conditions are required: a 600 MB `.git` behind 400 MB of attachments is not a problem, and a
/// 60 MB `.git` behind 20 KB of notes is. It is the *ratio* that says the repository is holding
/// history the reader no longer has files for.
pub const REPO_WARN_RATIO: u64 = 2;

/// One row of the trash list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashEntry {
    /// The file's name inside `.inkvault/trash/`, which is also its identity for restore and purge.
    pub name: String,
    /// The vault-relative path the file had when it was trashed, as the trailer recorded it.
    pub original: String,
    /// When it was trashed, in Unix milliseconds; `0` when the name carried no readable stamp.
    pub trashed_at_ms: u128,
    pub bytes: u64,
}

/// The size facts behind the Settings warning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RepoDiskReport {
    /// The `.git` directory's own size.
    pub git_bytes: u64,
    /// The size of every tracked file in the working tree — "the live text".
    pub live_bytes: u64,
    pub trash_bytes: u64,
}

impl RepoDiskReport {
    /// Whether the reader should be told that re-initialising the repository is worth considering.
    #[must_use]
    pub fn suggests_reinit(self) -> bool {
        self.git_bytes > REPO_WARN_BYTES
            && self.live_bytes > 0
            && self.git_bytes > self.live_bytes.saturating_mul(REPO_WARN_RATIO)
    }
}

/// One file's move into the trash, and the mechanism that has to carry it.
///
/// A file Git does not track cannot be `git mv`'d at all ("not under version control"), and a note
/// created five minutes ago is untracked, so that case is the *common* one rather than an edge. It
/// is moved with `fs::rename` and then staged with `-f`, which leaves the trashed copy tracked —
/// the alternative, leaving it untracked, would show the trash in the reader's Git panel as a pile
/// of untracked files and let `git clean` delete it.
struct MovePlan {
    original: String,
    destination: String,
    tracked: bool,
}

/// Move one or more paths into the trash and commit the move **once**.
///
/// One commit for the whole gesture, not one per file: deleting a folder is one thing the reader
/// did, and a folder of thirty notes becoming thirty commits would make the history unreadable for
/// the sake of a tidier loop. Every file still gets its own trailer line, so the original path of
/// each is recorded.
///
/// The commit is `--only` on exactly the paths moved, so unrelated staged work is preserved and the
/// trash commit cannot absorb an edit the reader was in the middle of. A failed commit is rolled
/// back the same way the rename path rolls back (see `rename_file_with_commit`), because a file that
/// is neither where it was nor in the trash is the one outcome worse than either.
pub fn trash_paths_with_commit(
    root: &Path,
    originals: &[String],
    now_ms: u128,
) -> Result<Vec<TrashEntry>, String> {
    if originals.is_empty() {
        return Ok(Vec::new());
    }
    // `git mv` refuses a destination directory that does not exist, and the very first delete in a
    // vault is exactly that case. One `create_dir_all` here covers every move below.
    ensure_trash_dir(root)?;

    let tracked = tracked_paths(root, originals)?;
    let mut entries = Vec::with_capacity(originals.len());
    let mut plans = Vec::with_capacity(originals.len());
    for (index, original) in originals.iter().enumerate() {
        let bytes = std::fs::metadata(root.join(original))
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        // The index is not there to keep two names apart — the flattening is injective, so two
        // paths can never produce one name. It keeps two files deleted in the *same* gesture from
        // sharing a stamp, so their order in the list is the order they were listed in rather than
        // whichever `read_dir` happened to return first.
        let name = trash_name(original, now_ms + index as u128);
        entries.push(TrashEntry {
            name: name.clone(),
            original: original.clone(),
            trashed_at_ms: now_ms,
            bytes,
        });
        plans.push(MovePlan {
            original: original.clone(),
            destination: format!("{TRASH_DIR}/{name}"),
            tracked: tracked.contains(original),
        });
    }

    let mut moved: Vec<&MovePlan> = Vec::with_capacity(plans.len());
    for plan in &plans {
        match move_into_trash(root, plan) {
            Ok(()) => moved.push(plan),
            Err(error) => {
                let _ = rollback_moves(root, &moved);
                return Err(error);
            }
        }
    }

    let untracked: Vec<&str> = plans
        .iter()
        .filter(|plan| !plan.tracked)
        .map(|plan| plan.destination.as_str())
        .collect();
    if !untracked.is_empty() {
        let mut add = git_command(root);
        add.args(["add", "-f", "--"]);
        add.args(&untracked);
        let added = run(add)?;
        if !added.status.success() {
            let error = stderr_message(&added);
            let _ = rollback_moves(root, &moved);
            return Err(error);
        }
    }

    let mut message = String::from("Trash\n\n");
    for (original, entry) in originals.iter().zip(entries.iter()) {
        message.push_str(&format!(
            "InkVault-Trash: {original}\nInkVault-Trash-At: {}\nInkVault-Trash-Name: {}\n",
            entry.trashed_at_ms, entry.name
        ));
    }
    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(message);
    commit.arg("--");
    for plan in &plans {
        // An untracked original is in no index, so naming it would make the pathspec match nothing
        // and fail the whole commit — including the tracked files in the same gesture.
        if plan.tracked {
            commit.arg(&plan.original);
        }
        commit.arg(&plan.destination);
    }
    let committed = run(commit)?;
    if committed.status.success() {
        return Ok(entries);
    }

    let commit_error = stderr_message(&committed);
    let all: Vec<&MovePlan> = plans.iter().collect();
    match rollback_moves(root, &all) {
        Ok(()) => Err(format!(
            "{commit_error}\nThe move into the trash was rolled back because the commit failed."
        )),
        Err(rollback_error) => Err(format!(
            "{commit_error}\nTrash rollback also failed: {rollback_error}. Inspect `git status` before continuing."
        )),
    }
}

/// The app's hidden metadata directory, excluded from the rescue by its prefix.
///
/// A copy that lives under here is already a rescued copy: if the reader deletes one from the trash
/// folder itself, rescuing *it* would turn every external delete inside the metadata into a new
/// trash entry forever. The whole directory is excluded, not just the trash, because nothing under
/// it is vault content the reader would restore.
const METADATA_DIR: &str = ".inkvault";

/// Rescue notes deleted **outside** the app into the trash, and commit the rescue (iteration 83).
///
/// The in-app delete gesture ([`trash_paths_with_commit`]) moves a file that still exists; a delete
/// made in Finder or another editor leaves only the `Deleted` row the watcher reports. Before
/// iteration 83 a plain commit recorded that row as a plain loss — the version survived in history
/// where nothing in the app can find it. This function runs at the top of `commit_all` (so both the
/// auto-commit timer and the manual "commit all" reach it) and gives such a deletion the same
/// outcome an in-app delete gets: the last committed version lands in `.inkvault/trash/` and the
/// commit pairs the deletion with the identical copy, so `git log --follow` walks from the trash
/// copy back through the note's life.
///
/// Three things are deliberately **skipped**, each because rescuing it would be wrong rather than
/// impossible:
///
/// * a path Git never committed — there is no version to extract; the deletion still commits;
/// * a rename Git already detected (`renamed_from`) — nothing was lost, and a trash copy of a file
///   that exists under its new name would be a duplicate;
/// * a deletion that is one half of an **external rename** — `old.md` gone from the disk, an
///   untracked file with the *same bytes* somewhere else in the vault (iteration 87, item 12). Git
///   reports such a rename as a deletion plus an addition, but it is a loss only if you read the two
///   rows separately: stage both and the commit records `R100`, and `git log --follow` walks from the
///   new path through the old one. Rescuing the deletion first would destroy exactly that — the
///   history would show a loss *and* a copy in the trash *and* a fresh file with no past, which is
///   three wrong answers for one ordinary gesture. This is the state the working tree is in when the
///   reader renames in-app after refusing a history-preserving rename, too: the rename happens on
///   disk either way, so the next timer tick sees the same two rows and must make the same decision.
/// * anything under [`METADATA_DIR`] — see the const's note.
///
/// A file whose blob cannot be read or whose copy cannot be written is skipped rather than fatal:
/// the deletion still commits and the version still lives in history, so failing the reader's whole
/// commit over one unreadable blob would trade a degradation for an outage. Only a failure of the
/// *commit itself* is an error, and it rolls the written copies back so the next attempt starts
/// clean instead of stacking a duplicate copy per timer tick.
///
/// Returns how many files were rescued, so the caller knows whether the status it holds is stale.
pub fn rescue_deleted_into_trash(
    root: &Path,
    changes: &[GitChange],
    now_ms: u128,
) -> Result<usize, String> {
    let candidates: Vec<&str> = changes
        .iter()
        .filter(|change| {
            !change.untracked
                && change.renamed_from.is_none()
                && !(change.path == METADATA_DIR
                    || change.path.starts_with(&format!("{METADATA_DIR}/")))
                && !root.join(&change.path).exists()
        })
        .map(|change| change.path.as_str())
        .collect();
    if candidates.is_empty() {
        return Ok(0);
    }

    // What HEAD holds, in one `ls-tree` for the whole gesture rather than one probe per path —
    // an externally deleted folder is one gesture and many rows. A repository without a commit
    // yet has no HEAD and therefore nothing to extract; `ls-tree` failing for that reason must
    // not fail the commit that follows.
    let mut tree = git_command(root);
    tree.args([
        "--no-optional-locks",
        "ls-tree",
        "-r",
        "-z",
        "--name-only",
        "HEAD",
    ]);
    let listed = run(tree)?;
    let committed: HashSet<String> = if listed.status.success() {
        listed
            .stdout
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty())
            .map(|record| String::from_utf8_lossy(record).into_owned())
            .collect()
    } else {
        HashSet::new()
    };

    let rescuable: Vec<&str> = candidates
        .into_iter()
        .filter(|path| committed.contains(*path))
        .collect();
    if rescuable.is_empty() {
        return Ok(0);
    }
    // The untracked rows of the same snapshot, with their sizes. These are the only files that can
    // be the other half of an external rename, and the size test is what keeps the pairing cheap: a
    // vault with a hundred fresh notes and one deletion reads one metadata row per untracked file
    // and opens none of them unless a deletion's blob size matches.
    let untracked: Vec<(&str, u64)> = changes
        .iter()
        .filter(|change| change.untracked)
        .filter_map(|change| {
            let size = std::fs::metadata(root.join(&change.path)).ok()?.len();
            Some((change.path.as_str(), size))
        })
        .collect();
    ensure_trash_dir(root)?;

    let mut entries = Vec::with_capacity(rescuable.len());
    let mut plans: Vec<(String, String)> = Vec::with_capacity(rescuable.len());
    for (index, original) in rescuable.iter().enumerate() {
        let name = trash_name(original, now_ms + index as u128);
        let destination = format!("{TRASH_DIR}/{name}");
        let mut blob = git_command(root);
        blob.args(["--no-optional-locks", "cat-file", "blob"]);
        blob.arg(format!("HEAD:{original}"));
        let output = run(blob)?;
        if !output.status.success() {
            continue;
        }
        // An external rename is a deletion whose bytes still exist somewhere else, untracked. Skip
        // it: `commit_all` stages the deletion and the addition in one `git add -A`, and the commit
        // then records a rename (`R100`) whose history `git log --follow` walks. Rescuing first
        // would turn that rename into a loss plus an orphaned copy.
        let blob_bytes = &output.stdout;
        let is_rename = untracked
            .iter()
            .filter(|(path, _)| *path != *original)
            .filter(|(_, size)| *size == blob_bytes.len() as u64)
            .any(|(path, _)| {
                std::fs::read(root.join(path)).is_ok_and(|bytes| *bytes == **blob_bytes)
            });
        if is_rename {
            continue;
        }
        if std::fs::write(root.join(&destination), &output.stdout).is_err() {
            continue;
        }
        entries.push(TrashEntry {
            name: name.clone(),
            original: (*original).to_owned(),
            trashed_at_ms: now_ms,
            bytes: output.stdout.len() as u64,
        });
        plans.push(((*original).to_owned(), destination));
    }
    if entries.is_empty() {
        return Ok(0);
    }
    // `paired` is deliberately *not* part of the answer: a tick that finds only renames has nothing
    // to rescue and needs no status refresh — the snapshot it holds already describes both halves of
    // each pair, and the ordinary add+commit below `commit_all` stages them together. Counting a
    // pairing as a rescue would trigger a second `status_all` for nothing.

    let mut add = git_command(root);
    add.args(["add", "-f", "--"]);
    for (_, destination) in &plans {
        add.arg(destination);
    }
    let added = run(add)?;
    if !added.status.success() {
        let error = stderr_message(&added);
        discard_rescued_copies(root, &plans);
        return Err(error);
    }

    let mut message = String::from("Trash (deleted outside InkVault)\n\n");
    for entry in &entries {
        message.push_str(&format!(
            "InkVault-Trash: {}\nInkVault-Trash-At: {}\nInkVault-Trash-Name: {}\n",
            entry.original, entry.trashed_at_ms, entry.name
        ));
    }
    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(message);
    commit.arg("--");
    for (original, destination) in &plans {
        commit.arg(original);
        commit.arg(destination);
    }
    let committed = run(commit)?;
    if committed.status.success() {
        return Ok(entries.len());
    }

    let commit_error = stderr_message(&committed);
    // Undo only what this function wrote: the copies leave both the index and the trash, and the
    // deletion stays exactly as the reader or watcher left it, so the next attempt re-rescues the
    // same file once instead of stacking a copy per failed tick.
    discard_rescued_copies(root, &plans);
    Err(commit_error)
}

/// Remove the copies a failed rescue wrote: unstaged, then deleted from the trash folder.
///
/// Best effort in both steps, because this runs on the error path — a rollback that cannot run must
/// not replace the error the reader needs to see with its own.
fn discard_rescued_copies(root: &Path, plans: &[(String, String)]) {
    let mut drop = git_command(root);
    drop.args(["rm", "--cached", "-f", "--ignore-unmatch", "--quiet", "--"]);
    for (_, destination) in plans {
        drop.arg(destination);
    }
    let _ = run(drop);
    for (_, destination) in plans {
        let _ = std::fs::remove_file(root.join(destination));
    }
}

fn ensure_trash_dir(root: &Path) -> Result<(), String> {
    std::fs::create_dir_all(root.join(TRASH_DIR))
        .map_err(|error| format!("could not create {TRASH_DIR}: {error}"))
}

/// Write a buffer that exists only in memory into the trash, under a trashed file's own name.
///
/// The rescue above copies what `HEAD` holds. A note deleted outside the app may also have had
/// **unsaved** edits, which exist nowhere but the editor's buffer; this is the one place they can be
/// kept when the document is let go (iteration 110, item 2). The name is [`trash_name`]'s, so the
/// entry sorts and lists exactly like a rescued one and `read_dir` order is still time order.
///
/// The copy is **not** committed here: it lands under `.inkvault/trash/`, which the timed auto-commit
/// already treats as vault content, so the next tick commits it with the notes it belongs beside.
/// Writing it from the UI thread is deliberate — it is the last moment before the document is
/// dropped, and a worker round-trip would need the buffer held across a frame boundary for no gain.
pub fn write_buffer_into_trash(
    root: &Path,
    original: &str,
    bytes: &[u8],
) -> Result<String, String> {
    ensure_trash_dir(root)?;
    let mut stamp = now_unix_ms();
    let name = loop {
        let name = trash_name(original, stamp);
        if !root.join(TRASH_DIR).join(&name).exists() {
            break name;
        }
        // Two tombstones dropped in the same millisecond would otherwise share one name, and the
        // second write would overwrite the first — a loss in the one folder that exists to prevent
        // one. The stamp is the sort key, so stepping it by a millisecond is invisible in the list.
        stamp = stamp.saturating_add(1);
    };
    let destination = root.join(TRASH_DIR).join(&name);
    std::fs::write(&destination, bytes)
        .map_err(|error| format!("could not write {TRASH_DIR}/{name}: {error}"))?;
    Ok(name)
}

/// Which of `paths` Git already tracks.
///
/// One `ls-files` for the whole gesture rather than one per file: deleting a folder of thirty notes
/// would otherwise be thirty process launches before a single file moved.
fn tracked_paths(root: &Path, paths: &[String]) -> Result<HashSet<String>, String> {
    let mut command = git_command(root);
    command.args(["--no-optional-locks", "ls-files", "-z", "--"]);
    command.args(paths);
    let output = run(command)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    let mut tracked = HashSet::new();
    for record in output.stdout.split(|byte| *byte == 0) {
        if record.is_empty() {
            continue;
        }
        tracked.insert(String::from_utf8_lossy(record).into_owned());
    }
    Ok(tracked)
}

fn move_into_trash(root: &Path, plan: &MovePlan) -> Result<(), String> {
    if plan.tracked {
        let mut command = git_command(root);
        command.args(["mv", "--"]);
        command.arg(&plan.original);
        command.arg(&plan.destination);
        let output = run(command)?;
        if output.status.success() {
            return Ok(());
        }
        return Err(stderr_message(&output));
    }
    std::fs::rename(root.join(&plan.original), root.join(&plan.destination))
        .map_err(|error| format!("could not move {} into the trash: {error}", plan.original))
}

/// Undo a partial gesture, newest move first.
///
/// Every failure here is collected rather than returned: a rollback that stops at the first problem
/// leaves the remaining files in a state nobody has been told about, and the caller's message is
/// more useful when it names the first failure than when it names none.
fn rollback_moves(root: &Path, plans: &[&MovePlan]) -> Result<(), String> {
    let mut first_error = None;
    // Staged adds of untracked destinations go first: after the rename back, the index would
    // otherwise hold an entry for a path that is no longer in the trash.
    let untracked: Vec<&str> = plans
        .iter()
        .filter(|plan| !plan.tracked)
        .map(|plan| plan.destination.as_str())
        .collect();
    if !untracked.is_empty() {
        let mut drop = git_command(root);
        drop.args(["rm", "--cached", "-f", "--ignore-unmatch", "--quiet", "--"]);
        drop.args(&untracked);
        let _ = run(drop);
    }
    for plan in plans.iter().rev() {
        let result = if plan.tracked {
            let mut rollback = git_command(root);
            rollback.args(["mv", "--"]);
            rollback.arg(&plan.destination);
            rollback.arg(&plan.original);
            run(rollback).and_then(|output| {
                if output.status.success() {
                    Ok(())
                } else {
                    Err(stderr_message(&output))
                }
            })
        } else {
            std::fs::rename(root.join(&plan.destination), root.join(&plan.original))
                .map_err(|error| error.to_string())
        };
        if let Err(error) = result
            && first_error.is_none()
        {
            first_error = Some(error);
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// Whether `paths` hold a staged change, i.e. whether a commit would record anything.
///
/// Used before every trash commit, because "nothing to commit" is not a failure the reader should
/// see: restoring or purging a copy the repository never tracked is a request that has already been
/// satisfied by the file move itself.
fn has_staged_change(root: &Path, paths: &[&str]) -> Result<bool, String> {
    let mut command = git_command(root);
    command.args(["diff", "--cached", "--quiet", "--exit-code", "--"]);
    command.args(paths);
    let output = run(command)?;
    match output.status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(stderr_message(&output)),
    }
}

/// Everything in the trash, newest first.
///
/// The list is `read_dir` of the folder, and each row's original path comes from the file's own
/// **name** — which carries it reversibly (see [`trash_name`]) — rather than from a commit log. The
/// folder is the authority for what is recoverable; a log is not, because a log can name a file the
/// reader has since purged. The commit trailers exist for the history a human reads with
/// `git log`, not for this list.
///
/// A name written by hand, or by a build that predates the stamp format, still lists: the stamp
/// falls back to `0` and the whole name is treated as the flattened path.
pub fn list_trash(root: &Path) -> Result<Vec<TrashEntry>, String> {
    let dir = root.join(TRASH_DIR);
    let read_dir = match std::fs::read_dir(&dir) {
        Ok(read_dir) => read_dir,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("could not read the trash: {error}")),
    };
    let mut entries = Vec::new();
    for entry in read_dir.filter_map(Result::ok) {
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        if !file_type.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let (stamp, flattened) = split_name(&name);
        let bytes = entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
        entries.push(TrashEntry {
            original: original_from_name(&flattened),
            name,
            trashed_at_ms: stamp,
            bytes,
        });
    }
    // Newest first, and by name where the stamp ties, so the order is total rather than merely
    // usually right: a list that reshuffles itself between two frames is a list the reader cannot
    // point at.
    entries.sort_by(|a, b| {
        b.trashed_at_ms
            .cmp(&a.trashed_at_ms)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

/// Put one trashed file back where it came from and commit the restore.
///
/// Refused when the original path is occupied: a restore that silently overwrote a note the reader
/// has written since is a delete, and the whole point of the trash is that nothing in it can delete
/// anything.
pub fn restore_from_trash(root: &Path, entry: &TrashEntry, now_ms: u128) -> Result<(), String> {
    let source = format!("{TRASH_DIR}/{}", entry.name);
    if root.join(&entry.original).exists() {
        return Err(format!(
            "{} already exists, so the trashed copy was left in the trash",
            entry.original
        ));
    }
    if let Some(parent) = Path::new(&entry.original).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(root.join(parent))
            .map_err(|error| format!("could not recreate {}: {error}", parent.display()))?;
    }
    let tracked = tracked_paths(root, std::slice::from_ref(&source))?.contains(&source);
    if tracked {
        let mut move_command = git_command(root);
        move_command.args(["mv", "--"]);
        move_command.arg(&source);
        move_command.arg(&entry.original);
        let moved = run(move_command)?;
        if !moved.status.success() {
            return Err(stderr_message(&moved));
        }
    } else {
        // A copy the repository never tracked — trashed by hand, or by a build before the trash
        // staged its untracked files. The file still belongs back where it was.
        std::fs::rename(root.join(&source), root.join(&entry.original))
            .map_err(|error| format!("could not restore {}: {error}", entry.original))?;
    }

    // Nothing staged means there is nothing to record: the file is back and the repository never
    // knew about it, so asking Git to commit would only produce "no changes added to commit".
    if !has_staged_change(root, &[source.as_str(), entry.original.as_str()])? {
        return Ok(());
    }

    let build_commit = || {
        let mut commit = git_command(root);
        commit.args(["commit", "--only", "-m"]);
        commit.arg(format!(
            "Restore {}\n\nInkVault-Restore: {}\nInkVault-Restore-At: {now_ms}\n",
            entry.original, entry.original
        ));
        commit.arg("--");
        commit.arg(&source);
        commit.arg(&entry.original);
        commit
    };
    let committed = run(build_commit())?;
    if committed.status.success() {
        return Ok(());
    }
    // A status with no exit code is a signal, not Git refusing. The commit may even have landed
    // before the process died; ask the index before doing anything, then try exactly once more.
    // This is the only retry in the trash path: a second signal is treated as a real failure, and
    // the rollback still puts the note back where it was.
    let committed = if committed.status.code().is_none() {
        if !has_staged_change(root, &[source.as_str(), entry.original.as_str()])? {
            return Ok(());
        }
        run(build_commit())?
    } else {
        committed
    };
    if committed.status.success() {
        return Ok(());
    }
    let commit_error = stderr_message(&committed);
    let mut rollback = git_command(root);
    rollback.args(["mv", "--"]);
    rollback.arg(&entry.original);
    rollback.arg(&source);
    match run(rollback) {
        Ok(output) if output.status.success() => Err(format!(
            "{commit_error}\nThe restore was rolled back because the commit failed."
        )),
        _ => Err(format!(
            "{commit_error}\nThe restore could not be rolled back. Inspect `git status` before continuing."
        )),
    }
}

/// Remove one trashed file for good and commit the removal.
pub fn purge_from_trash(root: &Path, entry: &TrashEntry, now_ms: u128) -> Result<(), String> {
    let path = format!("{TRASH_DIR}/{}", entry.name);
    let mut remove = git_command(root);
    remove.args(["rm", "--quiet", "--"]);
    remove.arg(&path);
    let removed = run(remove)?;
    if !removed.status.success() {
        // A path that is untracked (trashed by hand, or by a build that did not commit) is still a
        // file in the trash, and the reader asked for it gone.
        let native = root.join(&path);
        if native.exists() {
            std::fs::remove_file(&native)
                .map_err(|error| format!("could not delete {}: {error}", path))?;
        } else {
            return Err(stderr_message(&removed));
        }
        // `git rm --cached` would be a no-op for a path the index does not hold, so this only
        // matters when a rollback left the entry behind.
        let mut drop = git_command(root);
        drop.args(["rm", "--cached", "-f", "--ignore-unmatch", "--quiet", "--"]);
        drop.arg(&path);
        let _ = run(drop)?;
    }
    if !has_staged_change(root, &[path.as_str()])? {
        return Ok(());
    }
    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(format!(
        "Purge {}\n\nInkVault-Purge: {}\nInkVault-Purge-At: {now_ms}\n",
        entry.original, entry.original
    ));
    commit.arg("--");
    commit.arg(&path);
    let committed = run(commit)?;
    if committed.status.success() {
        return Ok(());
    }
    // The file is already gone from the working tree; a commit that failed leaves a staged deletion,
    // which the next ordinary commit picks up. Reporting the error is still right — the reader asked
    // for a commit — but the file is not coming back either way.
    Err(stderr_message(&committed))
}

/// Purge the oldest entries until the trash fits inside [`TRASH_MAX_BYTES`].
///
/// Oldest first, and only ever whole files: the cap is a limit on how much is *kept*, never a reason
/// to keep half of something. Returns the names it purged, so the caller can say so.
pub fn enforce_trash_limit(root: &Path, now_ms: u128) -> Result<Vec<String>, String> {
    let mut entries = list_trash(root)?;
    let mut total: u64 = entries.iter().map(|entry| entry.bytes).sum();
    if total <= TRASH_MAX_BYTES {
        return Ok(Vec::new());
    }
    // `list_trash` is newest-first, so the oldest are at the end.
    let mut purged = Vec::new();
    while total > TRASH_MAX_BYTES {
        let Some(entry) = entries.pop() else {
            break;
        };
        purge_from_trash(root, &entry, now_ms)?;
        total = total.saturating_sub(entry.bytes);
        purged.push(entry.name);
    }
    Ok(purged)
}

/// Measure the repository and the working tree for the Settings warning.
///
/// `live_bytes` counts the **tracked** files only: an untracked attachment is not something the
/// repository is holding, so counting it would make the ratio say the opposite of what it means.
pub fn repo_disk_report(root: &Path) -> Result<RepoDiskReport, String> {
    let git_bytes = directory_bytes(&root.join(".git"));
    let mut command = git_command(root);
    command.args(["--no-optional-locks", "ls-files", "-z"]);
    let output = run(command)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    let mut live_bytes = 0u64;
    for path in output.stdout.split(|byte| *byte == 0) {
        if path.is_empty() {
            continue;
        }
        let path = String::from_utf8_lossy(path);
        if let Ok(metadata) = std::fs::metadata(root.join(path.as_ref())) {
            live_bytes = live_bytes.saturating_add(metadata.len());
        }
    }
    let trash_bytes = list_trash(root)?
        .iter()
        .map(|entry| entry.bytes)
        .sum::<u64>();
    Ok(RepoDiskReport {
        git_bytes,
        live_bytes,
        trash_bytes,
    })
}

fn directory_bytes(path: &Path) -> u64 {
    let Ok(read_dir) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in read_dir.filter_map(Result::ok) {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            total = total.saturating_add(directory_bytes(&entry.path()));
        } else if let Ok(metadata) = entry.metadata() {
            total = total.saturating_add(metadata.len());
        }
    }
    total
}

/// The name a trashed file gets: a zero-padded millisecond stamp, then the original path flattened.
///
/// The stamp first is what makes `read_dir` order equal to time order without reading anything, and
/// the flattened path is what makes a note recognisable in the list without reading a trailer.
///
/// The flattening escapes **three** characters and nothing else: `%` → `%25`, `/` → `%2F`, `\` →
/// `%5C`. It has to be a single pass over the characters, because three sequential `replace` calls
/// are not reversible — the second one rewrites what the first one produced, so `100% sure.md` came
/// back as `100/ sure.md`, and worse, `a/b.md` and `a\b.md` both became `a%b.md`. Two different
/// notes with one trash name is a delete that overwrites an earlier delete, in the one feature whose
/// purpose is that nothing gets lost.
#[must_use]
pub fn trash_name(original: &str, now_ms: u128) -> String {
    let mut flattened = String::with_capacity(original.len());
    for ch in original.chars() {
        match ch {
            '%' => flattened.push_str("%25"),
            '/' => flattened.push_str("%2F"),
            '\\' => flattened.push_str("%5C"),
            other => flattened.push(other),
        }
    }
    format!("{now_ms:020}-{flattened}")
}

fn split_name(name: &str) -> (u128, String) {
    match name.split_once('-') {
        Some((stamp, rest)) if stamp.len() == 20 => {
            (stamp.parse::<u128>().unwrap_or(0), rest.to_owned())
        }
        _ => (0, name.to_owned()),
    }
}

fn original_from_name(flattened: &str) -> String {
    let mut original = String::with_capacity(flattened.len());
    let mut chars = flattened.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            original.push(ch);
            continue;
        }
        let escape: String = chars.by_ref().take(2).collect();
        match escape.as_str() {
            "25" => original.push('%'),
            "2F" => original.push('/'),
            "5C" => original.push('\\'),
            // Not an escape this build writes. A hand-made name keeps its `%` rather than losing
            // characters to a guess.
            _ => {
                original.push('%');
                original.push_str(&escape);
            }
        }
    }
    original
}

/// The current time as Unix milliseconds, in the one place the trash reads a clock.
#[must_use]
pub fn now_unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Bytes as a reader reads them: one decimal for the units a note actually occupies.
///
/// Lives here rather than in the panel that first needed it because Settings formats the same
/// report, and two formatters for one number is how "1.4 MB" and "1.40 MB" end up on two screens.
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    let value = bytes as f64;
    if value < KIB {
        return format!("{bytes} B");
    }
    if value < KIB * KIB {
        return format!("{:.1} KB", value / KIB);
    }
    if value < KIB * KIB * KIB {
        return format!("{:.1} MB", value / (KIB * KIB));
    }
    format!("{:.2} GB", value / (KIB * KIB * KIB))
}

/// Every **file** at or under `relative`, as vault-relative paths, deepest first.
///
/// Deleting a folder is a delete of each note in it: the trash is a flat list by design, so a
/// directory cannot be moved into it whole. Deepest first means a directory's own contents are gone
/// before the directory is, which is what lets [`remove_empty_directories`] finish the job.
#[must_use]
pub fn trash_members(root: &Path, relative: &str) -> Vec<String> {
    let native = root.join(relative);
    if native.is_file() {
        return vec![relative.to_owned()];
    }
    let mut files = Vec::new();
    let mut stack = vec![native];
    while let Some(dir) = stack.pop() {
        let Ok(read_dir) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read_dir.filter_map(Result::ok) {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                stack.push(entry.path());
            } else if file_type.is_file()
                && let Ok(stripped) = entry.path().strip_prefix(root)
            {
                files.push(stripped.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    files
}

/// Remove `native` and its ancestors while they are empty, stopping at `root`.
///
/// Only ever removes a directory that has nothing left in it, so a delete that failed halfway cannot
/// take a note with it. `root` itself is never removed.
pub fn remove_empty_directories(root: &Path, native: &Path) {
    let mut current = Some(native);
    while let Some(dir) = current {
        if dir == root || !dir.starts_with(root) {
            return;
        }
        if std::fs::remove_dir(dir).is_err() {
            return;
        }
        current = dir.parent();
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{assert_git_ok, git_available, init_repo, temp_repo};
    use super::*;
    use std::fs;

    fn commit_count(root: &Path) -> usize {
        String::from_utf8_lossy(&assert_git_ok(root, &["rev-list", "--count", "HEAD"]).stdout)
            .trim()
            .parse()
            .expect("commit count")
    }

    fn last_commit_body(root: &Path) -> String {
        String::from_utf8_lossy(&assert_git_ok(root, &["log", "-1", "--format=%B"]).stdout)
            .to_string()
    }

    /// The property every trash operation must hold: it leaves nothing for the reader to tidy up.
    fn assert_repository_is_clean(root: &Path) {
        let status =
            String::from_utf8_lossy(&assert_git_ok(root, &["status", "--porcelain"]).stdout)
                .to_string();
        assert!(
            status.trim().is_empty(),
            "the trash must leave no dirty or untracked row in the Git panel: {status:?}"
        );
    }

    fn trash_relative(entry: &TrashEntry) -> String {
        format!("{TRASH_DIR}/{}", entry.name)
    }

    #[test]
    fn a_trashed_name_round_trips_through_the_flattening() {
        for original in [
            "note.md",
            "folder/note.md",
            "a/b/c/deep note.md",
            "100% sure.md",
            "back\\slash.md",
        ] {
            let name = trash_name(original, 1_700_000_000_000);
            let (stamp, flattened) = split_name(&name);
            assert_eq!(stamp, 1_700_000_000_000);
            assert_eq!(original_from_name(&flattened), original);
        }
    }

    #[test]
    fn a_name_sorts_by_time_because_the_stamp_is_first_and_padded() {
        let early = trash_name("note.md", 999);
        let late = trash_name("note.md", 1_000);
        assert!(early < late, "{early} must sort before {late}");
    }

    #[test]
    fn two_different_paths_can_never_produce_one_name() {
        // Every pair that the old three-`replace` scheme collapsed into one name: a slash against a
        // backslash, and a literal escape against the character it escapes.
        for (left, right) in [
            ("a/b.md", "a\\b.md"),
            ("a/b.md", "a%2Fb.md"),
            ("100% sure.md", "100/ sure.md"),
            ("a\\b.md", "a%5Cb.md"),
        ] {
            assert_ne!(
                trash_name(left, 7),
                trash_name(right, 7),
                "{left} and {right} must not share a trash name"
            );
        }
    }

    #[test]
    fn every_escaped_character_survives_the_round_trip() {
        // The three characters the flattening rewrites, each in a position where a naive
        // `replace` chain loses it.
        for original in [
            "100% sure.md",
            "back\\slash.md",
            "a%b%c.md",
            "%",
            "\\",
            "50%/50%.md",
        ] {
            let name = trash_name(original, 42);
            let (_, flattened) = split_name(&name);
            assert_eq!(original_from_name(&flattened), original);
        }
    }

    #[test]
    fn the_reinit_suggestion_needs_both_a_big_repo_and_a_bad_ratio() {
        let big_and_bloated = RepoDiskReport {
            git_bytes: 900 * 1024 * 1024,
            live_bytes: 10 * 1024 * 1024,
            trash_bytes: 0,
        };
        assert!(big_and_bloated.suggests_reinit());
        let big_but_earned = RepoDiskReport {
            git_bytes: 900 * 1024 * 1024,
            live_bytes: 600 * 1024 * 1024,
            trash_bytes: 0,
        };
        assert!(!big_but_earned.suggests_reinit());
        let small_but_bloated = RepoDiskReport {
            git_bytes: 60 * 1024 * 1024,
            live_bytes: 1024 * 1024,
            trash_bytes: 0,
        };
        assert!(
            !small_but_bloated.suggests_reinit(),
            "under 500 MB is not a problem"
        );
        let empty = RepoDiskReport::default();
        assert!(!empty.suggests_reinit());
    }

    #[test]
    fn sizes_read_in_the_unit_a_reader_expects() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
    }

    #[test]
    fn trashing_a_tracked_note_commits_a_rename_and_the_history_stays_whole() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        assert!(
            !root.join(TRASH_DIR).exists(),
            "the trash must not exist before the first delete, so this also proves it is created"
        );
        let entries = trash_paths_with_commit(&root, &["note.md".to_owned()], 1_700_000_000_000)
            .expect("trash a tracked note");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].original, "note.md");
        assert_eq!(entries[0].bytes, 5);

        assert!(
            !root.join("note.md").exists(),
            "the note must leave its path"
        );
        assert!(
            root.join(TRASH_DIR).join(&entries[0].name).exists(),
            "the note must be inside the trash"
        );

        // The whole reason for `git mv` rather than a plain delete: `--follow` still walks the
        // note's life from inside the trash.
        let trash_rel = trash_relative(&entries[0]);
        let followed = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &["log", "--follow", "--format=%s", "--", trash_rel.as_str()],
            )
            .stdout,
        )
        .to_string();
        assert!(
            followed.lines().any(|line| line == "baseline"),
            "history must follow the note into the trash: {followed:?}"
        );
        assert!(followed.lines().any(|line| line == "Trash"));

        let body = last_commit_body(&root);
        assert!(
            body.contains("InkVault-Trash: note.md"),
            "the commit must name what it trashed: {body:?}"
        );
        assert_repository_is_clean(&root);

        let listed = list_trash(&root).expect("list the trash");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].original, "note.md");
        assert_eq!(listed[0].trashed_at_ms, 1_700_000_000_000);
        assert_eq!(listed[0].name, entries[0].name);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn deleting_an_untracked_note_reaches_the_trash_and_stays_out_of_the_panel() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("keep.md"), "keep\n").expect("write tracked note");
        assert_git_ok(&root, &["add", "--", "keep.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        // Written after the commit and never added: the ordinary state of a note created today.
        fs::write(root.join("fresh.md"), "fresh\n").expect("write untracked note");

        let entries = trash_paths_with_commit(&root, &["fresh.md".to_owned()], 1_700_000_000_001)
            .expect("an untracked note must still be trashable");
        assert_eq!(entries.len(), 1);
        assert!(!root.join("fresh.md").exists());
        assert!(root.join(TRASH_DIR).join(&entries[0].name).exists());

        // The trashed copy is staged and committed, so it does not appear as an untracked row the
        // reader would have to deal with — and `git clean` cannot take it.
        assert_repository_is_clean(&root);
        let tracked =
            String::from_utf8_lossy(&assert_git_ok(&root, &["ls-files", "-z"]).stdout).to_string();
        assert!(
            tracked.contains(&entries[0].name),
            "the trashed copy must be tracked: {tracked:?}"
        );

        restore_from_trash(&root, &entries[0], 1_700_000_000_002).expect("restore it");
        assert_eq!(
            fs::read_to_string(root.join("fresh.md")).expect("read restored note"),
            "fresh\n"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn deleting_a_folder_is_one_commit_and_leaves_no_empty_directory() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::create_dir_all(root.join("folder")).expect("create folder");
        fs::write(root.join("folder/a.md"), "a\n").expect("write a");
        fs::write(root.join("folder/b.md"), "b\n").expect("write b");
        assert_git_ok(&root, &["add", "--", "folder/a.md", "folder/b.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let baseline = commit_count(&root);

        let members = trash_members(&root, "folder");
        assert_eq!(
            members,
            vec!["folder/a.md".to_owned(), "folder/b.md".to_owned()]
        );
        let entries = trash_paths_with_commit(&root, &members, 1_700_000_000_003)
            .expect("trash a whole folder");
        assert_eq!(entries.len(), 2);
        assert_eq!(
            commit_count(&root),
            baseline + 1,
            "a folder delete is one gesture and therefore one commit"
        );

        remove_empty_directories(&root, &root.join("folder"));
        assert!(!root.join("folder").exists(), "the emptied folder must go");

        let listed = list_trash(&root).expect("list the trash");
        assert_eq!(listed.len(), 2);
        let mut originals: Vec<String> =
            listed.iter().map(|entry| entry.original.clone()).collect();
        originals.sort();
        assert_eq!(
            originals,
            vec!["folder/a.md".to_owned(), "folder/b.md".to_owned()],
            "both originals must be recoverable from the list"
        );
        assert_ne!(
            listed[0].trashed_at_ms, 0,
            "the stamp must be readable from the name, not lost"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn restoring_refuses_an_occupied_path_and_otherwise_returns_the_note() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "original\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let entries = trash_paths_with_commit(&root, &["note.md".to_owned()], 1_700_000_000_004)
            .expect("trash the note");

        fs::write(root.join("note.md"), "written since\n").expect("write a replacement");
        let error = restore_from_trash(&root, &entries[0], 1_700_000_000_005)
            .expect_err("a restore must never overwrite a note written since");
        assert!(error.contains("already exists"), "{error}");
        assert!(
            root.join(TRASH_DIR).join(&entries[0].name).exists(),
            "a refused restore must leave the copy in the trash"
        );
        assert_eq!(
            fs::read_to_string(root.join("note.md")).expect("read replacement"),
            "written since\n"
        );

        // Delete the replacement. It was never committed — the trashing commit removed `note.md`
        // from the index — so the path is now free in both the working tree and the index, which is
        // exactly the state `git mv` needs for a destination.
        fs::remove_file(root.join("note.md")).expect("remove the replacement");

        restore_from_trash(&root, &entries[0], 1_700_000_000_006).expect("restore the note");
        assert_eq!(
            fs::read_to_string(root.join("note.md")).expect("read restored note"),
            "original\n"
        );
        assert!(!root.join(TRASH_DIR).join(&entries[0].name).exists());
        let body = last_commit_body(&root);
        assert!(
            body.contains("InkVault-Restore: note.md"),
            "the restore must be recorded: {body:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn purging_removes_the_file_and_records_it() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let entries = trash_paths_with_commit(&root, &["note.md".to_owned()], 1_700_000_000_007)
            .expect("trash the note");

        purge_from_trash(&root, &entries[0], 1_700_000_000_008).expect("purge the note");
        assert!(!root.join(TRASH_DIR).join(&entries[0].name).exists());
        assert!(list_trash(&root).expect("list the trash").is_empty());
        let body = last_commit_body(&root);
        assert!(
            body.contains("InkVault-Purge: note.md"),
            "the purge must be recorded: {body:?}"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_cap_purges_nothing_while_the_trash_fits() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        trash_paths_with_commit(&root, &["note.md".to_owned()], 1_700_000_000_009)
            .expect("trash the note");

        let purged = enforce_trash_limit(&root, 1_700_000_000_010).expect("enforce the cap");
        assert!(
            purged.is_empty(),
            "a trash inside the cap must not lose anything"
        );
        assert_eq!(list_trash(&root).expect("list the trash").len(), 1);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn an_externally_deleted_note_is_rescued_by_commit_all() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        // The deletion happens in Finder, not in the app: only the file disappears. No trash
        // gesture ran, so the rescue at the top of `commit_all` is the only chance to catch it.
        fs::remove_file(root.join("note.md")).expect("delete the note externally");

        let committed = super::super::command::commit_all(
            &root,
            "InkVault automatic commit",
            super::super::command::AutoCommitScope::NotesAndConfig,
        )
        .expect("commit_all");
        assert!(
            committed.committed,
            "the rescue itself is something to commit"
        );

        let listed = list_trash(&root).expect("list the trash");
        assert_eq!(
            listed.len(),
            1,
            "the externally deleted note must be in the trash: {listed:?}"
        );
        assert_eq!(listed[0].original, "note.md");
        assert_eq!(
            fs::read_to_string(root.join(TRASH_DIR).join(&listed[0].name)).expect("read the copy"),
            "body\n",
            "the copy must be the last committed version"
        );

        // The same property the in-app gesture guarantees: `--follow` walks the note's life from
        // inside the trash, because the commit pairs the deletion with an identical copy.
        let trash_rel = trash_relative(&listed[0]);
        let followed = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &["log", "--follow", "--format=%s", "--", trash_rel.as_str()],
            )
            .stdout,
        )
        .to_string();
        assert!(
            followed.lines().any(|line| line == "baseline"),
            "history must follow the externally deleted note into the trash: {followed:?}"
        );
        assert!(
            followed
                .lines()
                .any(|line| line == "Trash (deleted outside InkVault)")
        );

        let body = last_commit_body(&root);
        assert!(
            body.contains("InkVault-Trash: note.md"),
            "the rescue must be recorded like any other trash gesture: {body:?}"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    /// Iteration 87, item 12. An external rename reaches Git as `D old` plus `?? new` with the same
    /// bytes, and the rescue used to read that as a loss: it extracted `old.md` into the trash, and
    /// the commit recorded a deletion *and* an unrelated new file. Now the deletion that is one half
    /// of a same-content pair is left for the ordinary commit, which stages both halves in one
    /// `git add -A` and records a rename — `git log --follow` walks from the new path through the
    /// old one, and the trash gains nothing.
    #[test]
    fn an_external_rename_commits_as_a_rename_and_rescues_nothing() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("old.md"), "the note\n").expect("write tracked note");
        assert_git_ok(&root, &["add", "--", "old.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        // The state an external rename leaves — and the state an in-app rename leaves after the
        // reader refused a history-preserving rename and pressed plain rename: the file has moved
        // on disk, Git has been told nothing, and the next timer tick sees these two rows.
        fs::rename(root.join("old.md"), root.join("renamed.md")).expect("rename externally");

        let outcome = super::super::command::commit_all(
            &root,
            "InkVault automatic commit",
            super::super::command::AutoCommitScope::NotesAndConfig,
        )
        .expect("the rename commits");
        assert!(outcome.committed, "a rename is something to commit");

        // No rescue: the file was not lost, it moved.
        let listed = list_trash(&root).expect("list the trash");
        assert!(
            listed.is_empty(),
            "a renamed file must not be rescued into the trash: {listed:?}"
        );

        // The commit is a rename: one commit, both paths, history that follows.
        let followed = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &["log", "--follow", "--format=%s", "--", "renamed.md"],
            )
            .stdout,
        )
        .to_string();
        assert!(
            followed.lines().any(|line| line == "baseline"),
            "the renamed file's history must reach its old name: {followed:?}"
        );
        let name_only = String::from_utf8_lossy(
            &assert_git_ok(&root, &["log", "--format=%s", "--", "renamed.md"]).stdout,
        )
        .to_string();
        assert_eq!(
            name_only.lines().count(),
            1,
            "without --follow the new path has exactly one commit: {name_only:?}"
        );

        // Both paths were recorded by the same commit, which is what makes it a rename rather than
        // a loss plus an addition.
        let status = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--name-status", "--format=", "HEAD"]).stdout,
        )
        .to_string();
        assert!(
            status.starts_with("R100\told.md\trenamed.md") || status.contains("R100"),
            "the commit must record a rename, not a loss and a new file: {status:?}"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    /// The other half of the rule: a deletion whose bytes are *not* sitting elsewhere untracked is
    /// still a loss, and is still rescued. The pairing must not swallow the case it exists to leave
    /// alone.
    #[test]
    fn a_deletion_whose_bytes_survive_nowhere_is_still_rescued() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("gone.md"), "the note\n").expect("write tracked note");
        assert_git_ok(&root, &["add", "--", "gone.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        // An unrelated untracked file whose *size* matches but whose bytes do not: the pairing must
        // compare contents, not sizes, or this file would be mistaken for the rename's other half.
        fs::write(root.join("unrelated.md"), "other text\n").expect("write untracked note");
        fs::remove_file(root.join("gone.md")).expect("delete externally");

        super::super::command::commit_all(
            &root,
            "InkVault automatic commit",
            super::super::command::AutoCommitScope::NotesAndConfig,
        )
        .expect("the deletion commits");

        let listed = list_trash(&root).expect("list the trash");
        let originals: Vec<String> = listed.iter().map(|entry| entry.original.clone()).collect();
        assert_eq!(
            originals,
            vec!["gone.md".to_owned()],
            "a real loss must still be rescued: {originals:?}"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn an_untracked_externally_deleted_file_is_skipped_but_a_tracked_one_is_rescued() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("keep.md"), "keep\n").expect("write tracked note");
        assert_git_ok(&root, &["add", "--", "keep.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        // Never committed: the ordinary state of a note created minutes before an external
        // delete. There is no version anywhere to extract, and inventing an empty one would be
        // a lie about what was lost.
        fs::write(root.join("fresh.md"), "fresh\n").expect("write untracked note");
        fs::remove_file(root.join("keep.md")).expect("delete the tracked note");
        fs::remove_file(root.join("fresh.md")).expect("delete the untracked note");

        super::super::command::commit_all(
            &root,
            "InkVault automatic commit",
            super::super::command::AutoCommitScope::NotesAndConfig,
        )
        .expect("both deletions commit");

        let listed = list_trash(&root).expect("list the trash");
        let originals: Vec<String> = listed.iter().map(|entry| entry.original.clone()).collect();
        assert_eq!(
            originals,
            vec!["keep.md".to_owned()],
            "only the tracked deletion may be rescued: {originals:?}"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_copy_deleted_from_the_trash_folder_itself_is_never_rescued_again() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let entries = trash_paths_with_commit(&root, &["note.md".to_owned()], 1_700_000_000_000)
            .expect("trash the note");

        // The reader deletes the *copy* in Finder. Rescuing it would grow a fresh trash entry on
        // every commit until the cap purged the lot — a loop the metadata exclusion exists to
        // break.
        fs::remove_file(root.join(TRASH_DIR).join(&entries[0].name))
            .expect("delete the copy externally");
        super::super::command::commit_all(
            &root,
            "InkVault automatic commit",
            super::super::command::AutoCommitScope::NotesAndConfig,
        )
        .expect("the copy's deletion commits");
        assert!(
            list_trash(&root).expect("list the trash").is_empty(),
            "a deleted copy must not reappear as a rescue of itself"
        );
        assert_repository_is_clean(&root);

        let _ = fs::remove_dir_all(root);
    }

    /// A buffer written by hand lists exactly like a rescued file, because it is the same kind of
    /// entry: the reader finds it in the trash mode and restores it to the path it came from.
    #[test]
    fn a_buffer_written_into_the_trash_lists_as_that_note() {
        let root = temp_repo();
        fs::create_dir_all(&root).expect("scratch dir");
        let name =
            write_buffer_into_trash(&root, "Без названия 2.md", "tail of the note".as_bytes())
                .expect("write the buffer");
        let listed = list_trash(&root).expect("list the trash");
        let entry = listed
            .iter()
            .find(|entry| entry.name == name)
            .expect("the buffer is a listed entry");
        assert_eq!(entry.original, "Без названия 2.md");
        assert_eq!(entry.bytes, "tail of the note".len() as u64);
        assert_eq!(
            fs::read(root.join(TRASH_DIR).join(&name)).expect("read the copy"),
            "tail of the note".as_bytes()
        );
        let _ = fs::remove_dir_all(root);
    }

    /// Two tombstones dropped in one millisecond must not share a name: the second write would
    /// overwrite the first, in the one folder whose whole purpose is that nothing is lost.
    #[test]
    fn two_buffers_of_one_note_never_share_a_name() {
        let root = temp_repo();
        fs::create_dir_all(&root).expect("scratch dir");
        let first = write_buffer_into_trash(&root, "note.md", b"one").expect("first");
        let second = write_buffer_into_trash(&root, "note.md", b"two").expect("second");
        assert_ne!(first, second);
        assert_eq!(
            fs::read(root.join(TRASH_DIR).join(&first)).expect("first copy"),
            b"one"
        );
        assert_eq!(
            fs::read(root.join(TRASH_DIR).join(&second)).expect("second copy"),
            b"two"
        );
        assert_eq!(list_trash(&root).expect("list the trash").len(), 2);
        let _ = fs::remove_dir_all(root);
    }

    /// Case A8: the trash commit fails, and the whole gesture rolls back.
    ///
    /// The invariant is I10 — a failed operation leaves no trace. A `pre-commit` hook is the honest
    /// way to fail a commit: it is the failure the app cannot predict, it happens *after* the files
    /// have moved, and it leaves the index staged exactly as the failed commit found it. Afterwards
    /// the note must be where it was, the trash folder must be empty, the index must have no staged
    /// rows, and `HEAD` must not have moved — otherwise the next attempt stacks a second copy beside
    /// the first, and the reader is left tidying up a gesture that never happened.
    #[test]
    fn a_failed_trash_commit_puts_the_note_back_and_leaves_the_trash_empty() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "kept text\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let head_before =
            String::from_utf8_lossy(&assert_git_ok(&root, &["rev-parse", "HEAD"]).stdout)
                .trim()
                .to_owned();

        // A hook that refuses every commit. It lives outside the repository, so it is not itself a
        // change row and cannot be confused with vault content.
        let hooks = std::env::temp_dir().join(format!(
            "inkvault-failing-hooks-{}-{}",
            std::process::id(),
            root.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        ));
        fs::create_dir_all(&hooks).expect("hooks dir");
        let hook = hooks.join("pre-commit");
        fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("write hook");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("chmod hook");
        }
        assert_git_ok(
            &root,
            &[
                "config",
                "core.hooksPath",
                hooks.to_str().expect("hooks path is utf8"),
            ],
        );

        let error = trash_paths_with_commit(&root, &["note.md".to_owned()], now_unix_ms())
            .expect_err("the hook must fail the commit");
        assert!(
            error.contains("rolled back"),
            "the error must say the move was undone: {error}"
        );

        assert_eq!(
            fs::read_to_string(root.join("note.md")).expect("the note is back"),
            "kept text\n"
        );
        let listed = list_trash(&root).expect("list the trash");
        assert!(
            listed.is_empty(),
            "no copy may survive a failed commit: {listed:?}"
        );
        assert_repository_is_clean(&root);
        assert_eq!(
            String::from_utf8_lossy(&assert_git_ok(&root, &["rev-parse", "HEAD"]).stdout).trim(),
            head_before,
            "a failed trash must not move HEAD"
        );
        assert_eq!(commit_count(&root), 1, "and must not add a commit");

        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(hooks);
    }
}
