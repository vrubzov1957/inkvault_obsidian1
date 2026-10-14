use super::{
    parse,
    worker::{FileStatus, GitChange, GitHistoryEntry, GitRepoState},
};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

const GIT_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

fn git_command(root: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .env("LC_ALL", "C");
    // Git is a console program, and a console program started by this GUI process flashes a terminal
    // window on Windows. One place covers every Git call in the app.
    crate::platform::hide_console_window(&mut command);
    command
}

fn run(mut command: Command) -> Result<Output, String> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not launch Git: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Could not capture Git stdout".to_owned())?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Could not capture Git stderr".to_owned())?;
    let stdout_reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let stderr_reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });

    let started = Instant::now();
    let status = loop {
        match child
            .try_wait()
            .map_err(|error| format!("Could not wait for Git: {error}"))?
        {
            Some(status) => break status,
            None if started.elapsed() >= GIT_COMMAND_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(format!(
                    "Git command timed out after {} seconds",
                    GIT_COMMAND_TIMEOUT.as_secs()
                ));
            }
            None => thread::sleep(Duration::from_millis(10)),
        }
    };
    let stdout = stdout_reader
        .join()
        .map_err(|_| "Git stdout reader thread panicked".to_owned())?
        .map_err(|error| format!("Could not read Git stdout: {error}"))?;
    let stderr = stderr_reader
        .join()
        .map_err(|_| "Git stderr reader thread panicked".to_owned())?
        .map_err(|error| format!("Could not read Git stderr: {error}"))?;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

fn stderr_message(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if stderr.is_empty() {
        format!("Git exited with status {}", output.status)
    } else {
        stderr
    }
}

pub fn probe_repo(root: &Path) -> GitRepoState {
    let version = Command::new("git")
        .arg("--version")
        .env("GIT_TERMINAL_PROMPT", "0")
        .output();
    match version {
        Err(error) => return GitRepoState::Unavailable(format!("Git is not available: {error}")),
        Ok(output) if !output.status.success() => {
            return GitRepoState::Unavailable(stderr_message(&output));
        }
        Ok(_) => {}
    }

    let mut command = git_command(root);
    command.args(["rev-parse", "--show-toplevel"]);
    let output = match run(command) {
        Ok(output) => output,
        Err(message) => return GitRepoState::Unavailable(message),
    };
    if !output.status.success() {
        let message = stderr_message(&output);
        if message.contains("not a git repository") {
            return GitRepoState::NotRepository;
        }
        return GitRepoState::Error(message);
    }

    let top = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if top.is_empty() {
        return GitRepoState::Error("Git returned an empty repository root".into());
    }
    let top_path = PathBuf::from(top);
    let canonical_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let canonical_top = top_path.canonicalize().unwrap_or(top_path.clone());
    if canonical_root == canonical_top {
        GitRepoState::Ready
    } else if canonical_root.starts_with(&canonical_top) {
        GitRepoState::InheritedRepository {
            top_level: top_path,
        }
    } else {
        GitRepoState::Error("Git repository root does not contain this vault".into())
    }
}

pub fn init_repo(root: &Path) -> Result<GitRepoState, String> {
    let mut command = git_command(root);
    command.args(["init", "--initial-branch=main"]);
    let output = run(command)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    match probe_repo(root) {
        GitRepoState::Ready => Ok(GitRepoState::Ready),
        state => Err(format!(
            "Git initialized but repository probe returned {state:?}"
        )),
    }
}

pub fn status_file(root: &Path, path: &str) -> Result<FileStatus, String> {
    let mut command = git_command(root);
    command.args([
        "--no-optional-locks",
        "status",
        "--porcelain=v2",
        "-z",
        "--untracked-files=all",
        "--",
    ]);
    command.arg(path);
    let output = run(command)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    Ok(parse::parse_porcelain_v2(&output.stdout))
}

pub fn status_all(root: &Path) -> Result<Vec<GitChange>, String> {
    let mut command = git_command(root);
    command.args([
        "--no-optional-locks",
        "status",
        "--porcelain=v2",
        "-z",
        "--untracked-files=all",
    ]);
    let output = run(command)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    parse_status_changes(&output.stdout)
}

fn parse_status_changes(bytes: &[u8]) -> Result<Vec<GitChange>, String> {
    let mut records = bytes.split(|byte| *byte == 0).peekable();
    let mut changes = Vec::new();
    while let Some(record) = records.next() {
        if record.is_empty() {
            continue;
        }
        let text = std::str::from_utf8(record)
            .map_err(|_| "Git status path is not valid UTF-8".to_owned())?;
        let kind = text.as_bytes()[0];
        let (xy, path, renamed_from) = match kind {
            b'1' => {
                let mut fields = text.splitn(9, ' ');
                let _kind = fields.next();
                let xy = fields.next().unwrap_or_default();
                for _ in 0..6 {
                    let _ = fields.next();
                }
                let path = fields.next().unwrap_or_default();
                (xy, path, None)
            }
            b'2' => {
                let mut fields = text.splitn(10, ' ');
                let _kind = fields.next();
                let xy = fields.next().unwrap_or_default();
                for _ in 0..7 {
                    let _ = fields.next();
                }
                let path = fields.next().unwrap_or_default();
                let original = records
                    .next()
                    .ok_or_else(|| "Git rename status is missing its original path".to_owned())?;
                let original = std::str::from_utf8(original)
                    .map_err(|_| "Git rename source path is not valid UTF-8".to_owned())?;
                (xy, path, Some(original.to_owned()))
            }
            b'?' => ("??", text.strip_prefix("? ").unwrap_or_default(), None),
            b'!' => continue,
            _ => continue,
        };
        if path.is_empty() {
            continue;
        }
        let mut chars = xy.chars();
        let x = chars.next().unwrap_or('.');
        let y = chars.next().unwrap_or('.');
        changes.push(GitChange {
            path: path.to_owned(),
            staged: x != '.' && x != '?',
            unstaged: y != '.' || xy == "??",
            untracked: xy == "??",
            renamed_from,
        });
    }
    changes.sort_by(|a, b| {
        a.path
            .to_lowercase()
            .cmp(&b.path.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(changes)
}

pub fn set_staged(root: &Path, path: &str, staged: bool) -> Result<(), String> {
    let status_paths = status_all(root)?
        .into_iter()
        .find(|change| change.path == path)
        .map(|change| {
            let mut paths = vec![change.path];
            if let Some(original) = change.renamed_from {
                paths.push(original);
            }
            paths
        })
        .unwrap_or_else(|| vec![path.to_owned()]);
    let mut command = git_command(root);
    if staged {
        command.args(["add", "-A", "--"]);
    } else {
        command.args(["reset", "--"]);
    }
    command.args(&status_paths);
    let output = run(command)?;
    if output.status.success() {
        return Ok(());
    }
    if !staged {
        // `git reset -- <path>` needs HEAD. A repository with staged files before its first
        // commit has no HEAD yet; removing only this path from the index is the safe equivalent.
        let mut fallback = git_command(root);
        fallback.args(["rm", "--cached", "--ignore-unmatch", "--"]);
        fallback.args(&status_paths);
        let fallback_output = run(fallback)?;
        if fallback_output.status.success() {
            return Ok(());
        }
    }
    Err(stderr_message(&output))
}

/// Stage or unstage every path in one git call (iteration 73, item 9).
///
/// The bulk form of [`set_staged`], used by the "stage all"/"unstage all" controls on the two
/// section headers. One process for the whole list rather than one per file: the git worker is
/// single-threaded, and a hundred `git add` launches would be a hundred process spawns on the panel's
/// own thread. The `!staged` fallback mirrors [`set_staged`]'s — a repository with no HEAD yet cannot
/// `reset`, so the paths are dropped from the index directly.
pub fn set_all_staged(root: &Path, paths: &[String], staged: bool) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut command = git_command(root);
    if staged {
        command.args(["add", "-A", "--"]);
    } else {
        command.args(["reset", "--"]);
    }
    command.args(paths);
    let output = run(command)?;
    if output.status.success() {
        return Ok(());
    }
    if !staged {
        let mut fallback = git_command(root);
        fallback.args(["rm", "--cached", "--ignore-unmatch", "--"]);
        fallback.args(paths);
        let fallback_output = run(fallback)?;
        if fallback_output.status.success() {
            return Ok(());
        }
    }
    Err(stderr_message(&output))
}

/// Discard a file's changes, returning it to the last committed snapshot (iteration 73, item 9).
///
/// `git checkout HEAD -- <path>` is the "last known snapshot" the reader asked for: it resets both
/// the index and the working tree for that one path, so a file that was both staged and edited comes
/// back to its committed state in one step.
///
/// A path no commit holds yet — a file created (and possibly staged) before its first commit, or a
/// brand-new untracked file — cannot be checked out. The reader's rule for that case is an **empty
/// file**, so the path is dropped from the index if it is there and then truncated. That is
/// deliberately not a deletion: the vault still lists the file, which is what "or an empty file if
/// there was no commit for it" asks for.
pub fn revert_change(root: &Path, path: &str) -> Result<(), String> {
    let mut command = git_command(root);
    command.args(["checkout", "HEAD", "--"]);
    command.arg(path);
    let output = run(command)?;
    if output.status.success() {
        return Ok(());
    }
    let mut unstage = git_command(root);
    unstage.args(["rm", "--cached", "--ignore-unmatch", "--"]);
    unstage.arg(path);
    let _ = run(unstage)?;
    std::fs::write(root.join(path), b"").map_err(|error| error.to_string())
}

fn ensure_staged_changes(root: &Path) -> Result<(), String> {
    let mut command = git_command(root);
    command.args(["diff", "--cached", "--quiet", "--exit-code"]);
    let output = run(command)?;
    match output.status.code() {
        Some(1) => Ok(()),
        Some(0) => Err("There are no staged changes to commit".into()),
        _ => Err(stderr_message(&output)),
    }
}

pub fn commit_staged(root: &Path, message: &str) -> Result<(), String> {
    ensure_staged_changes(root)?;
    let mut command = git_command(root);
    command.args(["commit", "-m"]);
    command.arg(message);
    let output = run(command)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(stderr_message(&output))
    }
}

pub fn commit_all(root: &Path, message: &str) -> Result<bool, String> {
    let changes = status_all(root)?;
    if changes.is_empty() {
        return Ok(false);
    }
    let mut add = git_command(root);
    add.args(["add", "-A", "--"]);
    for change in &changes {
        add.arg(&change.path);
        if let Some(original) = &change.renamed_from {
            add.arg(original);
        }
    }
    let output = run(add)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    commit_staged(root, message)?;
    Ok(true)
}

pub fn commit_file(root: &Path, path: &str, message: &str) -> Result<FileStatus, String> {
    let status = status_file(root, path)?;
    if !status.changed {
        return Ok(status);
    }
    if status.ignored && !status.untracked {
        return Err("The active note is ignored by Git".into());
    }

    let mut intent_to_add = false;
    if status.untracked {
        let mut add = git_command(root);
        add.args(["add", "--intent-to-add", "--"]);
        add.arg(path);
        let output = run(add)?;
        if !output.status.success() {
            return Err(stderr_message(&output));
        }
        intent_to_add = true;
    }

    // A detected rename is one destination row plus its source path (porcelain-v2 reports it that
    // way), and a path-limited commit that names only the destination splits the rename into an
    // addition plus a deletion. Naming both paths keeps it atomic. This was `commit_change`'s rule
    // until iteration 73 removed the per-row Commit control that was its only caller; folding it into
    // `commit_file` keeps the property on the path that still exists — the "commit active note"
    // command (`GitRequest::CommitFile`).
    let original = status_all(root)?
        .into_iter()
        .find(|change| change.path == path)
        .and_then(|change| change.renamed_from);
    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(message);
    commit.arg("--");
    if let Some(original) = original.as_deref() {
        commit.arg(original);
    }
    commit.arg(path);
    let output = run(commit)?;
    if !output.status.success() {
        let message = stderr_message(&output);
        if intent_to_add {
            let mut reset = git_command(root);
            reset.args(["reset", "--"]);
            reset.arg(path);
            let cleanup_failed = match run(reset) {
                Ok(output) => !output.status.success(),
                Err(_) => true,
            };
            if cleanup_failed {
                return Err(format!(
                    "{message}\nGit also could not clean up the temporary intent-to-add entry; run `git reset -- <file>` manually."
                ));
            }
        }
        return Err(message);
    }
    status_file(root, path)
}

pub fn has_history(root: &Path, path: &str) -> Result<bool, String> {
    let mut command = git_command(root);
    command.args([
        "--no-optional-locks",
        "log",
        "--follow",
        "--find-renames",
        "--find-copies",
        "-n1",
        "--format=%H",
        "--",
    ]);
    command.arg(path);
    let output = run(command)?;
    if !output.status.success() {
        let message = stderr_message(&output);
        if message.contains("does not have any commits yet")
            || message.contains("bad default revision")
        {
            return Ok(false);
        }
        return Err(message);
    }
    Ok(!String::from_utf8_lossy(&output.stdout).trim().is_empty())
}

/// Performs a history-preserving rename as one serialized Git transaction. The active path must
/// be Git-clean so the automatically-created rename commit cannot silently absorb unrelated note
/// edits. Unrelated staged paths are preserved by the path-limited `git commit --only`.
pub fn rename_file_with_commit(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let status = status_file(root, from)?;
    if status.changed {
        return Err(
            "The file has uncommitted Git changes. Commit/discard them first, or choose rename without Git history."
                .into(),
        );
    }
    if !has_history(root, from)? {
        return Err("The file no longer has Git history to preserve".into());
    }

    let mut move_command = git_command(root);
    move_command.args(["mv", "--"]);
    move_command.arg(from);
    move_command.arg(to);
    let moved = run(move_command)?;
    if !moved.status.success() {
        return Err(stderr_message(&moved));
    }

    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(format!("Rename {from} to {to}"));
    commit.arg("--");
    commit.arg(from);
    commit.arg(to);
    let committed = run(commit)?;
    if committed.status.success() {
        return Ok(());
    }

    let commit_error = stderr_message(&committed);
    let mut rollback = git_command(root);
    rollback.args(["mv", "--"]);
    rollback.arg(to);
    rollback.arg(from);
    match run(rollback) {
        Ok(output) if output.status.success() => Err(format!(
            "{commit_error}\nThe filesystem/index rename was rolled back because the commit failed."
        )),
        Ok(output) => Err(format!(
            "{commit_error}\nGit rename rollback also failed: {}. Inspect `git status` before continuing.",
            stderr_message(&output)
        )),
        Err(rollback_error) => Err(format!(
            "{commit_error}\nGit rename rollback could not run: {rollback_error}. Inspect `git status` before continuing."
        )),
    }
}

pub fn history_file(root: &Path, path: &str, limit: usize) -> Result<Vec<GitHistoryEntry>, String> {
    let mut command = git_command(root);
    command.args([
        "--no-optional-locks",
        "log",
        "--follow",
        "--find-renames",
        "--find-copies",
    ]);
    command.arg(format!("-n{}", limit.clamp(1, 100)));
    command.arg("--format=%x1e%H%x1f%cI%x1f%s");
    command.args(["--numstat", "-z", "--"]);
    command.arg(path);
    let output = run(command)?;
    if !output.status.success() {
        let message = stderr_message(&output);
        if message.contains("does not have any commits yet")
            || message.contains("bad default revision")
        {
            return Ok(Vec::new());
        }
        return Err(message);
    }
    parse::parse_history(&output.stdout)
}

pub fn read_historical_file(root: &Path, path: &str, oid: &str) -> Result<String, String> {
    let mut tree = git_command(root);
    tree.args(["--no-optional-locks", "ls-tree", "-z", oid, "--"]);
    tree.arg(path);
    let output = run(tree)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    let record = output
        .stdout
        .split(|byte| *byte == 0)
        .find(|record| !record.is_empty())
        .ok_or_else(|| "That file path does not exist in the selected commit".to_owned())?;
    let header_end = record
        .iter()
        .position(|byte| *byte == b'\t')
        .ok_or_else(|| "Git ls-tree returned malformed output".to_owned())?;
    let header = std::str::from_utf8(&record[..header_end])
        .map_err(|_| "Git ls-tree metadata is not valid UTF-8".to_owned())?;
    let mut parts = header.split_whitespace();
    let _mode = parts.next();
    let kind = parts.next().unwrap_or_default();
    let blob_oid = parts.next().unwrap_or_default();
    if kind != "blob" || blob_oid.is_empty() {
        return Err("The selected historical path is not a regular file".into());
    }

    let mut cat = git_command(root);
    cat.args(["cat-file", "blob", blob_oid]);
    let output = run(cat)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| "Historical note content is not valid UTF-8".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    fn git_available() -> bool {
        Command::new("git")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }

    /// A private directory for one test's scratch repository.
    ///
    /// The clock alone does not separate two tests running in parallel: macOS's `SystemTime::now`
    /// granularity is coarser than a nanosecond, so back-to-back calls return the same instant and
    /// the two tests then share a repository -- racing on `.git/index.lock` and failing with "File
    /// exists" roughly one run in three. A process-wide counter makes the name unique even when the
    /// clock repeats.
    fn temp_repo() -> PathBuf {
        static NEXT_REPO: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let sequence = NEXT_REPO.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "inkvault-git-scope-{}-{nonce}-{sequence}",
            std::process::id()
        ))
    }

    fn raw_git(root: &Path, args: &[&str]) -> Output {
        // Test repositories must not inherit Homebrew/system template hooks. Some Git installs
        // copy template hooks through multiple configured template paths and can fail `git init`
        // with `File exists`, making the integration test host-dependent before InkVault code is
        // exercised at all. An explicit empty per-test template directory keeps init deterministic.
        let template_dir = root.join(".inkvault-empty-git-template");
        fs::create_dir_all(&template_dir).expect("create empty git template dir");
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("GIT_TEMPLATE_DIR", &template_dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_LITERAL_PATHSPECS", "1")
            .env("LC_ALL", "C")
            .output()
            .expect("git command")
    }

    fn assert_git_ok(root: &Path, args: &[&str]) -> Output {
        let output = raw_git(root, args);
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    #[test]
    fn parses_workspace_status_with_staged_unstaged_and_rename() {
        let bytes = b"1 M. N... 100644 100644 100644 abc def staged.md\0\
1 .M N... 100644 100644 100644 abc def dirty name.md\0\
? new.md\0\
2 R. N... 100644 100644 100644 abc def R100 renamed.md\0old.md\0";
        let changes = parse_status_changes(bytes).expect("status parse");
        assert_eq!(changes.len(), 4);
        assert!(
            changes
                .iter()
                .any(|change| change.path == "staged.md" && change.staged && !change.unstaged)
        );
        assert!(
            changes
                .iter()
                .any(|change| change.path == "dirty name.md" && !change.staged && change.unstaged)
        );
        assert!(
            changes
                .iter()
                .any(|change| change.path == "new.md" && change.untracked)
        );
        assert!(changes.iter().any(|change| change.path == "renamed.md"
            && change.renamed_from.as_deref() == Some("old.md")));
    }

    #[test]
    fn committing_one_detected_rename_keeps_unrelated_staged_work() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        fs::create_dir_all(&root).expect("create repo dir");
        assert_git_ok(&root, &["init", "--initial-branch=main"]);
        assert_git_ok(&root, &["config", "user.name", "InkVault Test"]);
        assert_git_ok(
            &root,
            &["config", "user.email", "inkvault-test@example.invalid"],
        );

        fs::write(root.join("old.md"), "rename me\n").expect("write rename source");
        fs::write(root.join("unrelated.md"), "base\n").expect("write unrelated baseline");
        assert_git_ok(&root, &["add", "--", "old.md", "unrelated.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        assert_git_ok(&root, &["mv", "--", "old.md", "new.md"]);
        fs::write(root.join("unrelated.md"), "staged unrelated\n").expect("change unrelated");
        assert_git_ok(&root, &["add", "--", "unrelated.md"]);

        commit_file(&root, "new.md", "rename only").expect("commit detected rename");
        let committed = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &[
                    "show",
                    "--format=",
                    "--name-status",
                    "--find-renames",
                    "HEAD",
                ],
            )
            .stdout,
        )
        .to_string();
        assert!(
            committed
                .lines()
                .any(|line| line.starts_with('R') && line.contains("\told.md\tnew.md")),
            "individual change commit should keep the rename atomic: {committed:?}"
        );
        let still_staged = String::from_utf8_lossy(
            &assert_git_ok(&root, &["diff", "--cached", "--name-only"]).stdout,
        )
        .to_string();
        assert_eq!(still_staged.trim(), "unrelated.md");

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn commit_history_and_historical_read_are_strictly_file_scoped() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        fs::create_dir_all(&root).expect("create repo dir");
        assert_git_ok(&root, &["init", "--initial-branch=main"]);
        assert_git_ok(&root, &["config", "user.name", "InkVault Test"]);
        assert_git_ok(
            &root,
            &["config", "user.email", "inkvault-test@example.invalid"],
        );

        fs::write(root.join("a.md"), "a baseline\n").expect("write a baseline");
        fs::write(root.join("b.md"), "b baseline\n").expect("write b baseline");
        assert_git_ok(&root, &["add", "--", "a.md", "b.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::write(root.join("a.md"), "a changed\n").expect("write a change");
        fs::write(root.join("b.md"), "b staged but unrelated\n").expect("write b change");
        assert_git_ok(&root, &["add", "--", "b.md"]);

        let after = commit_file(&root, "a.md", "a.md").expect("file-scoped commit");
        assert!(
            !after.changed,
            "active file should be clean after its own commit"
        );

        let committed_names = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--pretty=format:", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert!(committed_names.lines().any(|line| line == "a.md"));
        assert!(!committed_names.lines().any(|line| line == "b.md"));

        let still_staged = String::from_utf8_lossy(
            &assert_git_ok(&root, &["diff", "--cached", "--name-only"]).stdout,
        )
        .to_string();
        assert_eq!(
            still_staged.trim(),
            "b.md",
            "unrelated staged state must survive"
        );

        let a_history = history_file(&root, "a.md", 20).expect("a history");
        assert_eq!(
            a_history.first().map(|entry| entry.subject.as_str()),
            Some("a.md")
        );
        let b_history = history_file(&root, "b.md", 20).expect("b history");
        assert!(
            b_history.iter().all(|entry| entry.subject != "a.md"),
            "history for b.md must not leak commits that touched only a.md"
        );

        let oid = a_history.first().expect("a commit").oid.clone();
        assert_eq!(
            read_historical_file(&root, "a.md", &oid).expect("historical a"),
            "a changed\n"
        );
        assert_eq!(
            read_historical_file(&root, "b.md", &oid).expect("historical b"),
            "b baseline\n",
            "reading a commit through b.md must resolve only b.md's blob"
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn committing_an_untracked_note_preserves_unrelated_staged_changes() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        fs::create_dir_all(&root).expect("create repo dir");
        assert_git_ok(&root, &["init", "--initial-branch=main"]);
        assert_git_ok(&root, &["config", "user.name", "InkVault Test"]);
        assert_git_ok(
            &root,
            &["config", "user.email", "inkvault-test@example.invalid"],
        );

        fs::write(root.join("existing.md"), "base\n").expect("write baseline");
        assert_git_ok(&root, &["add", "--", "existing.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::write(root.join("existing.md"), "staged unrelated\n").expect("stage unrelated");
        assert_git_ok(&root, &["add", "--", "existing.md"]);
        fs::write(root.join("new-note.md"), "new note\n").expect("write untracked note");

        let after =
            commit_file(&root, "new-note.md", "new-note.md").expect("commit untracked note");
        assert!(!after.changed);
        let committed_names = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--pretty=format:", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert_eq!(committed_names.trim(), "new-note.md");
        let still_staged = String::from_utf8_lossy(
            &assert_git_ok(&root, &["diff", "--cached", "--name-only"]).stdout,
        )
        .to_string();
        assert_eq!(still_staged.trim(), "existing.md");

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn git_rename_commits_only_the_rename_and_history_follows_old_path() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        fs::create_dir_all(&root).expect("create repo dir");
        assert_git_ok(&root, &["init", "--initial-branch=main"]);
        assert_git_ok(&root, &["config", "user.name", "InkVault Test"]);
        assert_git_ok(
            &root,
            &["config", "user.email", "inkvault-test@example.invalid"],
        );

        fs::write(root.join("old.md"), "historical body\n").expect("write old note");
        fs::write(root.join("unrelated.md"), "base\n").expect("write unrelated");
        assert_git_ok(&root, &["add", "--", "old.md", "unrelated.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        assert!(has_history(&root, "old.md").expect("history probe"));

        fs::write(root.join("unrelated.md"), "staged unrelated\n").expect("change unrelated");
        assert_git_ok(&root, &["add", "--", "unrelated.md"]);

        rename_file_with_commit(&root, "old.md", "new.md").expect("Git rename");
        assert!(!root.join("old.md").exists());
        assert!(root.join("new.md").exists());

        let rename_status = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &[
                    "show",
                    "--format=",
                    "--name-status",
                    "--find-renames",
                    "HEAD",
                ],
            )
            .stdout,
        )
        .to_string();
        assert!(
            rename_status
                .lines()
                .any(|line| { line.starts_with('R') && line.contains("\told.md\tnew.md") }),
            "rename commit must be recognized as a rename: {rename_status:?}"
        );

        let still_staged = String::from_utf8_lossy(
            &assert_git_ok(&root, &["diff", "--cached", "--name-only"]).stdout,
        )
        .to_string();
        assert_eq!(still_staged.trim(), "unrelated.md");

        let history = history_file(&root, "new.md", 20).expect("renamed history");
        assert!(history.len() >= 2);
        let baseline = history
            .iter()
            .find(|entry| entry.subject == "baseline")
            .expect("baseline history follows rename");
        assert_eq!(baseline.historical_path, "old.md");
        assert_eq!(
            read_historical_file(&root, &baseline.historical_path, &baseline.oid)
                .expect("historical old path"),
            "historical body\n"
        );

        let _ = fs::remove_dir_all(root);
    }
}
