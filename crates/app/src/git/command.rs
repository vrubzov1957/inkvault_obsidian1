use super::{
    parse,
    worker::{FileStatus, GitHistoryEntry, GitRepoState},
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

    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    commit.arg(message);
    commit.arg("--");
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
        time::{SystemTime, UNIX_EPOCH},
    };

    fn git_available() -> bool {
        Command::new("git")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn temp_repo() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("inkvault-git-scope-{}-{nonce}", std::process::id()))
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
