//! Scratch repositories for the Git tests.
//!
//! Every Git test needs the same four things — a `git` that exists, a private directory, a way to
//! run a raw command, and an assertion that says which command failed — and there are now two
//! modules that need them (`command` and `trash`). They live here rather than being copied, because
//! two copies of `temp_repo` are two naming schemes, and the day one of them collides is the day a
//! test fails in a way that reads like a Git bug.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// A private directory for one test's scratch repository.
///
/// The clock alone does not separate two tests running in parallel: macOS's `SystemTime::now`
/// granularity is coarser than a nanosecond, so back-to-back calls return the same instant and the
/// two tests then share a repository — racing on `.git/index.lock` and failing with "File exists"
/// roughly one run in three. A process-wide counter makes the name unique even when the clock
/// repeats.
pub(super) fn temp_repo() -> PathBuf {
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

pub(super) fn raw_git(root: &Path, args: &[&str]) -> Output {
    // Test repositories must not inherit Homebrew/system template hooks. Some Git installs
    // copy template hooks through multiple configured template paths and can fail `git init`
    // with `File exists`, making the integration test host-dependent before InkVault code is
    // exercised at all. An explicit empty per-test template directory keeps init deterministic.
    //
    // It lives *outside* the repository on purpose: a directory created inside it would be an
    // untracked row in `git status`, so any test asserting that an operation left the working tree
    // clean would fail on scaffolding rather than on behaviour.
    let template_dir = std::env::temp_dir().join(format!(
        "inkvault-empty-git-template-{}-{}",
        std::process::id(),
        root.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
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

pub(super) fn assert_git_ok(root: &Path, args: &[&str]) -> Output {
    let output = raw_git(root, args);
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// A repository with a commit identity, ready to receive files.
///
/// The identity is configured per repository rather than read from the host's global config: a CI
/// machine with no `user.email` would otherwise fail every commit here with "Please tell me who you
/// are", which is a failure of the machine, not of the code under test.
pub(super) fn init_repo(root: &Path) {
    fs::create_dir_all(root).expect("create repo dir");
    assert_git_ok(root, &["init", "--initial-branch=main"]);
    assert_git_ok(root, &["config", "user.name", "InkVault Test"]);
    assert_git_ok(
        root,
        &["config", "user.email", "inkvault-test@example.invalid"],
    );
}
