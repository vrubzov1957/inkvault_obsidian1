use super::{
    parse,
    worker::{FileStatus, GitChange, GitHistoryEntry, GitRepoState},
};
use crate::platform::paths::comparable_path;
use std::{
    collections::HashSet,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::{Mutex, OnceLock},
    thread,
    time::{Duration, Instant},
};

const GIT_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

/// How long one candidate gets to answer `--version` while the executable is being looked for.
///
/// Shorter than a Git command's own timeout on purpose: this runs before the first frame's Git
/// state is known, it is allowed to try several paths, and a Git that cannot print its version in
/// five seconds is not a Git this app can drive. A candidate that hangs is left behind and the
/// next one is tried, so a broken shim on `PATH` cannot hold the app at the loading state.
const GIT_LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);

/// The name Git is launched by when the reader's `PATH` has it.
const GIT_PROGRAM_NAME: &str = "git";

/// Where the Git executable is for this process.
///
/// The app shells out to Git (the architecture record is
/// `docs/architecture/inkvault-git-integration-research-v1.md`), so Git is the only external
/// program it needs — and that requirement used to be implicit: one bare `Command::new` call, and a raw
/// `io::Error` for a reader who has none. Two ordinary readers do not have one:
///
/// * a fresh Windows install, where Git is a separate download;
/// * **every macOS GUI launch**, because LaunchServices starts an application with
///   `PATH=/usr/bin:/bin:/usr/sbin:/sbin` — Homebrew's `git` lives in `/opt/homebrew/bin`, so a
///   reader who installed Git and can run it in a terminal still has a Git the app cannot find.
///
/// So the launch path is resolved **once** from the reader's `PATH` *and* from the locations a
/// desktop install puts it, and "no Git at all" becomes a state the window can explain instead of
/// an error string that only the Git panel ever showed.
///
/// This keeps Git a process rather than a linked library. The alternative (`gix`) was researched
/// and rejected for this milestone: it would have to reimplement LFS, `rev-parse`'s own worktree
/// rules, `%cI`, rename detection and the porcelain status the app already parses — a second Git
/// with divergent semantics, for a dependency that is a five-minute install on Windows and one
/// command on macOS. The record is ADR-0166.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitBinary {
    /// The program to launch, in a spelling a process launcher accepts.
    Found(PathBuf),
    /// Nothing answered `--version`. The candidates that were tried are kept so the diagnosis can
    /// name them instead of saying "unavailable".
    Missing { searched: Vec<String> },
}

/// The reader's explicit choice of Git executable.
///
/// A portable install the reader unzipped somewhere, or a version they keep beside the app, is a
/// path nothing else can guess. Read from the environment rather than from the settings file
/// because it has to be known before the settings are loaded — the first Git probe is dispatched
/// while the window is being built.
const GIT_OVERRIDE_VARIABLE: &str = "INKVAULT_GIT";

/// The process-wide answer, so a session with no Git pays one failed lookup instead of one per
/// probe, per keystroke and per changed file.
fn lookup_cell() -> &'static Mutex<Option<GitBinary>> {
    static RESOLVED: OnceLock<Mutex<Option<GitBinary>>> = OnceLock::new();
    RESOLVED.get_or_init(|| Mutex::new(None))
}

/// The Git executable, resolving it on first use.
#[must_use]
pub fn git_binary() -> GitBinary {
    let mut guard = lookup_cell()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(answer) = guard.as_ref() {
        return answer.clone();
    }
    let answer = resolve_git_binary(&GitSearch::from_environment(), probe_git_version);
    if let GitBinary::Missing { searched } = &answer {
        tracing::warn!(
            target: "inkvault::git",
            tried = ?searched,
            "no Git executable answered --version"
        );
    }
    *guard = Some(answer.clone());
    answer
}

/// The reader-facing sentence for a session with no Git.
///
/// One copy for every Git surface: two sentences about the same fact is how a reader ends up
/// believing there are two problems. It asks for a restart rather than a Retry because the
/// executable answer is cached for the process; the download link beside it opens the page for
/// this platform.
#[must_use]
pub fn git_missing_guidance() -> &'static str {
    if cfg!(target_os = "windows") {
        "Git is not installed. Version history, diffs and commits need it. Install Git, then \
         restart InkVault."
    } else if cfg!(target_os = "macos") {
        "Git is not installed, or it is installed somewhere InkVault does not look. Install it with \
         `xcode-select --install` or `brew install git`, then restart InkVault."
    } else {
        "Git is not installed. Install it with your package manager (for example \
         `sudo apt install git`), then restart InkVault."
    }
}

/// The reader-facing sentence for a machine that has Git but no Git LFS (iteration 104, item 4).
///
/// Media never goes into ordinary Git, so a vault without Git LFS cannot keep its pictures in
/// history. The sentence names this platform's own install step and says who configures the
/// repository: InkVault runs `git lfs install --local` itself the first time media is committed, so
/// the reader does **not** have to run the global `git lfs install`. Naming both here is what keeps a
/// reader from believing they did something wrong when they only installed the package.
#[must_use]
pub fn git_lfs_missing_guidance() -> &'static str {
    if cfg!(target_os = "windows") {
        "Git LFS is not installed. Media — every file that is not a note or the vault file — is kept \
         in Git LFS, not in ordinary Git. Install it with `winget install GitHub.GitLFS` (or from \
         https://git-lfs.com), then restart InkVault. InkVault enables it for this vault itself."
    } else if cfg!(target_os = "macos") {
        "Git LFS is not installed. Media — every file that is not a note or the vault file — is kept \
         in Git LFS, not in ordinary Git. Install it with `brew install git-lfs`, then restart \
         InkVault. InkVault enables it for this vault itself."
    } else {
        "Git LFS is not installed. Media — every file that is not a note or the vault file — is kept \
         in Git LFS, not in ordinary Git. Install it with your package manager (for example \
         `sudo apt install git-lfs`), then restart InkVault. InkVault enables it for this vault \
         itself."
    }
}

/// Where to send a reader who has Git but no Git LFS.
#[must_use]
pub fn git_lfs_download_url() -> &'static str {
    "https://git-lfs.com"
}

/// Where to send a reader who has no Git.
#[must_use]
pub fn git_download_url() -> &'static str {
    if cfg!(target_os = "windows") {
        "https://git-scm.com/download/win"
    } else if cfg!(target_os = "macos") {
        "https://git-scm.com/download/mac"
    } else {
        "https://git-scm.com/download/linux"
    }
}

/// The places Git is looked for, as values rather than as reads of the process environment, so the
/// order is testable without a host that happens to have those directories.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GitSearch {
    /// `INKVAULT_GIT`, when set: a path, or a bare program name.
    override_program: Option<PathBuf>,
    /// Directories that hold a `git` a GUI launch's `PATH` does not contain.
    directories: Vec<PathBuf>,
}

impl GitSearch {
    /// The real search for this process.
    fn from_environment() -> Self {
        Self {
            override_program: std::env::var_os(GIT_OVERRIDE_VARIABLE)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from),
            directories: platform_git_directories(),
        }
    }
}

/// The executable's file name on this platform.
fn git_executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "git.exe"
    } else {
        GIT_PROGRAM_NAME
    }
}

/// Every program that is tried, in order.
///
/// The order is the reader's own answer first (an explicit override, then `PATH`), then the
/// desktop-install locations. A wrong override falls through rather than failing the session: the
/// reader's mistake should cost them the override, not version history.
fn candidate_programs(search: &GitSearch) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(2 + search.directories.len());
    if let Some(program) = search.override_program.as_ref() {
        candidates.push(program.clone());
    }
    candidates.push(PathBuf::from(GIT_PROGRAM_NAME));
    for directory in &search.directories {
        candidates.push(directory.join(git_executable_name()));
    }
    let mut seen = Vec::with_capacity(candidates.len());
    candidates.retain(|candidate| {
        if seen.contains(candidate) {
            return false;
        }
        seen.push(candidate.clone());
        true
    });
    candidates
}

/// Resolve among the candidates, using `probe` for the "does this program answer" question.
fn resolve_git_binary(search: &GitSearch, probe: impl Fn(&Path) -> bool) -> GitBinary {
    let candidates = candidate_programs(search);
    for candidate in &candidates {
        if probe(candidate) {
            return GitBinary::Found(candidate.clone());
        }
    }
    GitBinary::Missing {
        searched: candidates
            .iter()
            .map(|candidate| candidate.display().to_string())
            .collect(),
    }
}

/// Whether one candidate is a Git that runs.
///
/// `--version` is the question because every Git since 1.0 answers it, it needs no repository, and
/// it is the one call that cannot be perturbed by the reader's configuration. The first line is
/// checked as well as the exit status: a directory called `git` on `PATH`, a wrapper that prints an
/// error and exits zero, or an unrelated program with the same name must not be adopted as Git and
/// then fail on every later command.
fn probe_git_version(program: &Path) -> bool {
    let mut command = Command::new(program);
    command
        .arg("--version")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    crate::platform::hide_console_window(&mut command);
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= GIT_LOOKUP_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(_) => return false,
        }
    };
    if !status.success() {
        return false;
    }
    let mut stdout = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    stdout.trim_start().starts_with("git version")
}

/// The directories a desktop install puts Git in, for this platform.
///
/// Only the ones that exist are kept, so the candidate list a diagnosis prints names real paths.
/// Environment-driven rather than hard-coded to `C:` — the project already learned that lesson with
/// the shader compiler lookup (`scripts/windows_fxc.sh`), where an assumed drive made a correct
/// install invisible.
fn platform_git_directories() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    let join = |base: &std::ffi::OsStr, rest: &[&str]| {
        let mut path = PathBuf::from(base);
        for part in rest {
            path.push(part);
        }
        path
    };
    if cfg!(target_os = "windows") {
        for variable in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(variable) {
                directories.push(join(&base, &["Git", "cmd"]));
                directories.push(join(&base, &["Git", "bin"]));
            }
        }
        if let Some(base) = std::env::var_os("LOCALAPPDATA") {
            directories.push(join(&base, &["Programs", "Git", "cmd"]));
        }
        if let Some(base) = std::env::var_os("USERPROFILE") {
            directories.push(join(&base, &["scoop", "apps", "git", "current", "cmd"]));
        }
        if let Some(base) = std::env::var_os("ProgramData") {
            directories.push(join(&base, &["chocolatey", "bin"]));
        }
    } else if cfg!(target_os = "macos") {
        // `/opt/homebrew` is Apple Silicon's prefix and `/usr/local` the Intel one; the App Store
        // command line tools live where the LaunchServices PATH already looks, but listing it keeps
        // the diagnosis complete.
        for directory in [
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/opt/local/bin",
            "/usr/bin",
        ] {
            directories.push(PathBuf::from(directory));
        }
    } else {
        for directory in [
            "/usr/bin",
            "/usr/local/bin",
            "/snap/bin",
            "/var/lib/flatpak/exports/bin",
        ] {
            directories.push(PathBuf::from(directory));
        }
    }
    directories.retain(|directory| directory.is_dir());
    directories
}

/// The one way this app starts Git.
///
/// Every Git launch has to carry the same three things, and each of them was missing from at least
/// one call site before this constructor existed:
///
/// * **`CREATE_NO_WINDOW`.** Git is a console program, and a release build is a GUI-subsystem
///   process. Without the flag Windows allocates a console for the child, paints it, and tears it
///   down when Git exits -- the empty terminal window the reader saw for a second at every launch.
///   The startup probe's `git --version` was the launch that showed it, because it is the first
///   process the app ever spawns.
/// * **The environment.** Credential prompts are off (a background operation must never block), the
///   pathspec magic is off (the app passes vault-relative paths), and the output locale is stable
///   (the probe recognises Git's own "not a git repository" sentence).
/// * **The path spelling.** On Windows the vault root is a canonicalized `\\?\C:\…` path, and Git
///   for Windows cannot use a verbatim path. [`crate::platform::paths::external_tool_path`] rewrites
///   it into the plain form.
fn git_program() -> Command {
    // A resolved path when there is one, and the plain name when there is not: the fallback keeps
    // the ordinary error path (a failed spawn, which every caller already reports) instead of
    // inventing a second failure mode here. `probe_repo` is the gate that turns "no Git at all"
    // into `GitRepoState::Missing` before any other command is asked to run.
    let binary = git_binary();
    let program = match &binary {
        GitBinary::Found(program) => program.clone(),
        GitBinary::Missing { .. } => PathBuf::from(GIT_PROGRAM_NAME),
    };
    let mut command = Command::new(program);
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .env("LC_ALL", "C")
        .env(
            "PATH",
            child_search_path(
                std::env::var_os("PATH").as_deref(),
                &git_search_directories(&binary),
            ),
        );
    crate::platform::hide_console_window(&mut command);
    command
}

/// Where Git finds its own subcommands, in front of the caller's `PATH` (iteration 104, item 4).
///
/// `git lfs` is not part of Git: it is `git-lfs` looked up as a subcommand, first on Git's own
/// exec-path and then on the **child's** `PATH`. The same is true of the `git-lfs filter-process`
/// Git starts for every path routed to LFS. Resolving `git` itself by absolute path does not help
/// with either, and that gap is what the field report hit:
///
/// * a macOS GUI launch inherits LaunchServices' `PATH=/usr/bin:/bin:/usr/sbin:/sbin`;
/// * `/usr/bin/git` answers `--version`, so the app has a Git;
/// * `/usr/bin/git lfs version` answers `git: 'lfs' is not a git command` because `git-lfs` lives in
///   `/opt/homebrew/bin`, which that `PATH` does not name;
/// * [`git_lfs_available`] therefore said "no LFS", and [`ensure_media_lfs_for_paths`] refused every
///   media file in a repository whose `.gitattributes` routes pictures to LFS — the reader's
///   "cannot stage jpg/webp" with a sentence saying Git LFS was not installed, while it was.
///
/// The answer is the directory the resolved executable lives in (plus, on Windows, the two sibling
/// `bin` trees `git.exe`'s install root keeps its helpers in), then every desktop-install directory
/// the app already searches for Git itself, then the inherited `PATH` unchanged and in order. The
/// inherited entries are kept because a reader's own `PATH` is still the first place *their* tools
/// live; they are simply no longer the only place `git-lfs` can be found in.
fn git_search_directories(binary: &GitBinary) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let GitBinary::Found(program) = binary
        && let Some(parent) = program.parent()
    {
        directories.push(parent.to_path_buf());
        // A Git for Windows install keeps `git-lfs.exe` in `mingw64/bin` or `usr/bin`, while `git.exe`
        // sits in `cmd/`. Only those layouts are added, and only where the directories exist, so a
        // stock `C:\Program Files\Git\cmd` install reaches its own helper without a second PATH rule.
        if cfg!(target_os = "windows")
            && let Some(root) = parent.parent()
        {
            for sibling in ["mingw64/bin", "usr/bin", "cmd"] {
                let candidate = root.join(sibling);
                if candidate.is_dir() {
                    directories.push(candidate);
                }
            }
        }
    }
    directories.extend(platform_git_directories());
    directories
}

/// A `PATH` value with `extra` in front of `existing`, each entry once (iteration 104, item 4).
///
/// Order matters: the resolved Git's own directory has to win over a different `git-lfs` the reader
/// may have put on `PATH`, because the pair that runs together is the pair that expects each other.
/// Empty entries are dropped (an empty `PATH` element means "the current directory", which is not a
/// place a Git helper should ever be loaded from), duplicates are dropped, and an unrepresentable
/// path — one containing the list separator — falls back to `existing` rather than silently losing
/// the caller's whole search path.
fn child_search_path(existing: Option<&std::ffi::OsStr>, extra: &[PathBuf]) -> std::ffi::OsString {
    let mut entries: Vec<PathBuf> = Vec::with_capacity(extra.len() + 4);
    for directory in extra {
        if directory.as_os_str().is_empty() || entries.contains(directory) {
            continue;
        }
        entries.push(directory.clone());
    }
    if let Some(existing) = existing {
        for directory in std::env::split_paths(existing) {
            if directory.as_os_str().is_empty() || entries.contains(&directory) {
                continue;
            }
            entries.push(directory);
        }
    }
    match std::env::join_paths(&entries) {
        Ok(path) => path,
        Err(_) => existing.map_or_else(std::ffi::OsString::new, std::ffi::OsStr::to_os_string),
    }
}

/// A Git command whose **repository discovery is anchored to `root`**.
///
/// `current_dir` is the anchor and `-C` is the belt to its braces: `-C` alone was what the app used,
/// and it silently stopped naming the vault on Windows because the argument was the verbatim form Git
/// cannot `chdir` into. That left Git discovering a repository from the launcher's working directory
/// instead -- which is how the reader got `C:\Users\User` as "the repository this vault is inside".
///
/// `current_dir` accepts a verbatim path (the Windows API does); `-C` does not, so the argument is
/// the converted spelling when there is one and the path itself when there is not. Both always name
/// the same directory, so the two spellings can never disagree about the repository.
pub(super) fn git_command(root: &Path) -> Command {
    let mut command = git_program();
    command.current_dir(root);
    command.arg("-C").arg(
        crate::platform::paths::external_tool_path(root).unwrap_or_else(|| root.to_path_buf()),
    );
    command
}

pub(super) fn run(command: Command) -> Result<Output, String> {
    run_with_stdin(command, None)
}

/// Run one Git child, optionally feeding `input` to its stdin while both output pipes are drained.
///
/// The stdin writer is a separate thread so a large batch (every path in a vault) cannot fill the
/// pipe and deadlock against Git writing its answer before reading the next path.
fn run_with_stdin(mut command: Command, input: Option<&[u8]>) -> Result<Output, String> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not launch Git: {error}"))?;
    let stdin_writer = input.map(|bytes| {
        let mut stdin = child.stdin.take().expect("piped stdin was requested");
        let bytes = bytes.to_vec();
        thread::spawn(move || {
            let _ = stdin.write_all(&bytes);
        })
    });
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
                if let Some(writer) = stdin_writer {
                    let _ = writer.join();
                }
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
    if let Some(writer) = stdin_writer {
        let _ = writer.join();
    }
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

pub(super) fn stderr_message(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if stderr.is_empty() {
        format!("Git exited with status {}", output.status)
    } else {
        stderr
    }
}

pub fn probe_repo(root: &Path) -> GitRepoState {
    // The executable is answered once per process. `Missing` is a *state*, not an error: the app is
    // fully usable without Git, and the window can explain how to get version history. No process is
    // spawned here when the lookup already failed, so a machine without Git is not asked to launch a
    // program that does not exist on every probe.
    if let GitBinary::Missing { .. } = git_binary() {
        return GitRepoState::Missing;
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
    // Compared in one spelling: `root` is canonical (verbatim on Windows) and Git answers in its
    // own plain form. `comparable_path` removes the verbatim prefix from both, so equality and
    // ancestry are the same question on every platform.
    let canonical_root =
        comparable_path(&root.canonicalize().unwrap_or_else(|_| root.to_path_buf()));
    let canonical_top = comparable_path(&top_path.canonicalize().unwrap_or(top_path.clone()));
    classify_repository(
        &canonical_root,
        &canonical_top,
        top_path,
        user_home_directory().as_deref(),
    )
}

/// The reader's home directory, canonicalized and in the same spelling Git answers with.
fn user_home_directory() -> Option<PathBuf> {
    let home = directories::BaseDirs::new()?.home_dir().to_path_buf();
    Some(comparable_path(&home.canonicalize().unwrap_or(home)))
}

/// What a repository top-level means for a vault, as a pure function of three paths.
///
/// `vault` and `top` are already canonical and in one spelling; `top_spelling` is the path Git
/// printed, which is what the reader is shown. The rule is deliberately *not* "any ancestor is an
/// inherited repository":
///
/// * `top == vault` -- the vault owns its repository: [`GitRepoState::Ready`].
/// * `top == home` -- a repository whose worktree is the user's home directory is a container for
///   everything the reader owns (a dotfiles repository, or a stray `git init`), not the vault's
///   project. Every vault on the machine is "inside" it, so taking it seriously would disable
///   one-click Git everywhere -- the reader's report, with `C:\Users\User` as the wrong root. The
///   vault answers [`GitRepoState::NotRepository`] and may initialize its own repository, which is
///   the safe outcome: a nested repository never writes into the home one.
/// * any other ancestor -- a project that encloses the vault. Initializing another repository inside
///   it would be surprising, and treating the project as the vault's would let one-click commit
///   touch files outside the vault, so the state is [`GitRepoState::InheritedRepository`].
/// * not an ancestor -- Git and the app disagree about what was probed; that is an error, not a
///   state to guess at.
fn classify_repository(
    vault: &Path,
    top: &Path,
    top_spelling: PathBuf,
    home: Option<&Path>,
) -> GitRepoState {
    if vault == top {
        return GitRepoState::Ready;
    }
    if !vault.starts_with(top) {
        return GitRepoState::Error("Git repository root does not contain this vault".into());
    }
    if home == Some(top) {
        return GitRepoState::NotRepository;
    }
    GitRepoState::InheritedRepository {
        top_level: top_spelling,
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
    let mut changes = parse_status_changes(&output.stdout)?;
    // OS junk never becomes a row (ADR-0248). `git status` reports `.DS_Store` as untracked until a
    // rule names it, and a panel whose first row is Finder's bookkeeping is the reader's report. The
    // filter lives here rather than in the panel so that every consumer — the list, the commit, the
    // trash rescue, the rename preflight — sees the same repository; a display-only filter would
    // leave "Commit all" able to record the very file the reader cannot see.
    changes.retain(|change| !is_os_junk_path(&change.path));
    Ok(changes)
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
    let changes = status_all(root)?;
    let mut status_paths = changes
        .iter()
        .find(|change| change.path == path)
        .map(|change| {
            let mut paths = vec![change.path.clone()];
            if let Some(original) = change.renamed_from.clone() {
                paths.push(original);
            }
            paths
        })
        .unwrap_or_else(|| vec![path.to_owned()]);
    // A move Git did not report as one arrives as two rows; staging one half is what split the
    // history. Both halves travel together, exactly as the auto-commit's single `git add -A` does
    // (iteration 106, item 2).
    if let Some(partner) = rename_partner(root, &changes, path)
        && !status_paths.contains(&partner)
    {
        status_paths.push(partner);
    }
    // A staged media file must go through the LFS mapping even when the reader never enabled
    // media auto-commits (iteration 102, item 8). The mapping is repository state, so it is written
    // *before* `git add`, and the file that carries it is staged with the media.
    if staged && ensure_media_lfs_for_paths(root, &status_paths)? {
        status_paths.push(GIT_ATTRIBUTES_PATH.to_owned());
    }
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
    // A rename is one change with two paths, and both halves have to be staged together or Git
    // records an addition plus a still-unstaged deletion: the commit then holds only the new file
    // and `git log --follow` stops at the move. The per-row control (`set_staged`) has always
    // expanded the pair; the bulk one did not, and the bulk one is what the reader pressed before
    // Commit (iteration 106, item 2).
    let changes = status_all(root)?;
    let mut paths = paths.to_vec();
    for path in paths.clone() {
        let mut partners = Vec::new();
        if let Some(original) = changes
            .iter()
            .find(|change| change.path == path)
            .and_then(|change| change.renamed_from.clone())
        {
            partners.push(original);
        }
        if let Some(partner) = rename_partner(root, &changes, &path) {
            partners.push(partner);
        }
        for partner in partners {
            if !paths.contains(&partner) {
                paths.push(partner);
            }
        }
    }
    if staged && ensure_media_lfs_for_paths(root, &paths)? {
        paths.push(GIT_ATTRIBUTES_PATH.to_owned());
    }
    let mut command = git_command(root);
    if staged {
        command.args(["add", "-A", "--"]);
    } else {
        command.args(["reset", "--"]);
    }
    // Borrowed: the `!staged` fallback below needs the same list after this process has run.
    command.args(&paths);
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

/// The other half of a move that Git did not report as one.
///
/// `git status` pairs an index entry with a working-tree entry to detect a rename, so a move made
/// outside InkVault arrives as **two** rows: `D old.md` and `?? folder/new.md`. The auto-commit has
/// always staged both in one `git add -A`, which is why the timer records `R100` and the history
/// follows; the sidebar's per-file and per-section controls stage one path at a time, and staging one
/// half is what split the history — the commit recorded an addition, the deletion stayed in the
/// working tree, and `git log --follow` stopped at the move (iteration 106, item 2).
///
/// This is the pairing rule those controls were missing, and it is the same rule the trash rescue
/// already uses to recognise an external move: **bytes equal to `HEAD`**. Size is compared first so a
/// vault of new notes opens nothing unless a deletion's size matches, and a genuinely new file can
/// never be mistaken for a move because its bytes are not the deleted blob's bytes.
///
/// Symmetric on purpose: staging the new half pairs it with the deletion, and staging the deletion
/// pairs it with the new file. The reader may click either row.
fn rename_partner(root: &Path, changes: &[GitChange], path: &str) -> Option<String> {
    let change = changes.iter().find(|change| change.path == path)?;
    // Git already named the pair, and `set_staged` stages it from `renamed_from`.
    if change.renamed_from.is_some() {
        return None;
    }
    if change.untracked {
        // The new half: an untracked file whose committed twin is gone from the disk.
        let bytes = std::fs::read(root.join(&change.path)).ok()?;
        return changes
            .iter()
            .filter(|other| {
                !other.untracked && other.renamed_from.is_none() && !root.join(&other.path).exists()
            })
            .find(|other| {
                head_blob(root, &other.path).is_some_and(|blob| blob.as_slice() == bytes.as_slice())
            })
            .map(|other| other.path.clone());
    }
    if root.join(&change.path).exists() {
        // Still on disk: not a deletion, so there is no other half.
        return None;
    }
    // The deletion: an untracked file holding the bytes this path had in `HEAD`.
    let blob = head_blob(root, &change.path)?;
    changes
        .iter()
        .filter(|other| other.untracked)
        .filter(|other| {
            std::fs::metadata(root.join(&other.path))
                .is_ok_and(|meta| meta.len() == blob.len() as u64)
        })
        .find(|other| std::fs::read(root.join(&other.path)).is_ok_and(|file| file == blob))
        .map(|other| other.path.clone())
}

/// The bytes `HEAD` holds for `path`, or `None` when the path is not committed.
fn head_blob(root: &Path, path: &str) -> Option<Vec<u8>> {
    let mut command = git_command(root);
    command.args(["--no-optional-locks", "cat-file", "blob"]);
    command.arg(format!("HEAD:{path}"));
    let output = run(command).ok()?;
    output.status.success().then_some(output.stdout)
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

/// What the timed auto-commit is allowed to record.
///
/// The reader's rule, in their words: "по умолчанию коммитим md и центральный json", plus media when
/// they say so. The scope is a parameter rather than a constant because the choice lives in Settings
/// (`git_auto_commit_media`), and a typed enum keeps the two call sites from disagreeing about which
/// boolean means what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoCommitScope {
    /// Notes (`.md`), JSON configuration (including `.inkvault/vault.json`) and the repository's
    /// control files.
    NotesAndConfig,
    /// The same, plus media and every other non-note file the vault holds.
    NotesConfigAndMedia,
}

/// Files the timed auto-commit never commits on its own, whatever the scope: the Finder's and
/// Windows' own bookkeeping. The vault scanner already refuses to list these as files, and
/// [`status_all`] refuses to report them as changes, so no panel can offer one (ADR-0248).
const OS_JUNK_FILES: &[&str] = &[".DS_Store", "Thumbs.db", "desktop.ini"];

/// The line that opens the OS-junk block InkVault writes into `.gitignore`.
const OS_JUNK_IGNORE_MARKER: &str = "# InkVault: OS junk is never part of the vault";

/// The line that closes that block.
const OS_JUNK_IGNORE_END: &str = "# InkVault: OS junk is never part of the vault — end";

/// The comment that explains the block to a reader who opens the file in another editor.
const OS_JUNK_IGNORE_NOTE: &str =
    "# Finder, Explorer and GNOME leave these next to the notes; they are not notes.";

/// The vault's own configuration file, relative to the vault root.
const VAULT_CONFIG_PATH: &str = ".inkvault/vault.json";

/// The file Git reads to decide which paths go to LFS.
pub const GIT_ATTRIBUTES_PATH: &str = ".gitattributes";

/// The file Git reads to decide which paths are not part of the repository at all.
///
/// A vault file like any other as far as the reader is concerned: it is listed in the tree, it is
/// committed with the notes, and it is never routed through LFS (ADR-0248).
pub const GITIGNORE_PATH: &str = ".gitignore";

/// The line that marks the block InkVault wrote, so a second pass never duplicates it.
const MEDIA_LFS_MARKER: &str = "# InkVault: media through Git LFS";

/// The sentence a caller gets when the repository requires Git LFS but the executable is absent.
///
/// It is a sentinel, not prose: the window owns the reader-facing sentence (iteration 97's rule,
/// finished here for staging). A raw `git add` failure would otherwise reach the toast as
/// `git-lfs filter-process: git-lfs: command not found`, which names neither the file nor the fix.
pub const GIT_LFS_MISSING_ERROR: &str = "GIT_LFS_MISSING";

/// Whether a Git error is the missing-`git-lfs` filter failure.
///
/// Git prints the message on stderr and exits non-zero; the exact wording is not stable across
/// versions, so the two stable parts are matched: the missing executable and the filter process.
#[must_use]
pub fn is_git_lfs_missing_error(message: &str) -> bool {
    message == GIT_LFS_MISSING_ERROR
        || (message.contains("git-lfs") && message.contains("command not found"))
        || message.contains("git-lfs filter-process")
}

/// The line that ends the managed `.gitattributes` block (iteration 104, item 4).
///
/// The older block had only a marker and a list of extensions, which made "replace the mapping"
/// impossible to do without guessing where it ended. A close marker makes the block a *range* the
/// app owns, so a wider rule can replace a narrower one without touching a line the reader wrote.
const MEDIA_LFS_BLOCK_END: &str = "# InkVault: media through Git LFS — end";

/// The patterns the managed block writes, in order. The catch-all is first and the exemptions after
/// it, because **the last matching pattern wins** in `.gitattributes` — that ordering *is* the rule.
///
/// The rule the reader asked for (iteration 104, item 4): a note, the vault's own configuration
/// and JSON configuration files are stored as ordinary Git objects; everything else is media and
/// belongs in the LFS store. It replaced a fixed extension list, which meant a `.zip`, a `.psd` or
/// an extension nobody had thought of silently travelled as a blob while a `.png` did not — two
/// answers to the same question, decided by a list that could only ever be incomplete.
///
/// JSON joined the ordinary-object side in iteration 115, item 4: the vault's own file, an imported
/// `.obsidian/*.json` and any other JSON configuration the app reads are text, not media. Routing
/// them through LFS made the default auto-commit leave them behind whenever Git LFS was absent —
/// the "only one JSON is committed" report — and a cloned vault could not read its configuration
/// before installing the helper.
///
/// `.gitattributes` itself is exempt for a reason that is not stylistic: Git reads it from the
/// working tree *and* from every clone, so a pointer file there would be a repository whose own
/// routing rules cannot be read until LFS is installed. `.gitignore` is exempt for the same reason.
const MEDIA_LFS_PATTERNS: &[&str] = &[
    "* filter=lfs diff=lfs merge=lfs -text",
    "*.md !filter !diff !merge text",
    "*.json !filter !diff !merge text",
    ".inkvault/vault.json !filter !diff !merge text",
    ".gitattributes !filter !diff !merge text",
    ".gitignore !filter !diff !merge text",
];

/// What one timed auto-commit ended up doing.
///
/// The notice is built from this rather than from a bare boolean, so "committed" and "committed, and
/// the media went to the LFS store" can never be the same sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitOutcome {
    /// Whether a commit was actually made.
    pub committed: bool,
    /// Whether this commit's media travelled through Git LFS.
    pub media_via_lfs: bool,
    /// Media was in scope but Git LFS is not installed, so it was left in the working tree rather
    /// than stored as an ordinary blob (iteration 104, item 4). Notes and the vault config were still
    /// committed: the reader's writing is not hostage to a missing helper, but the reader is told
    /// which half stayed behind.
    pub media_skipped: bool,
}

impl CommitOutcome {
    /// What the reader should be told, or `None` when there is nothing to say.
    ///
    /// A tick that committed nothing produces no notice at all: the timer fired on its own, and a
    /// message about work the reader never asked for is noise. That is the reader's "не создавать
    /// коммит, если изменений нет", stated where the notice is built.
    ///
    /// The *fact* leaves here; the sentence is the window's (iteration 97, item 2). This function
    /// used to return `"Committed all Git changes"`, which is interface text in a module that has
    /// none and therefore the one place the Russian catalog could not reach — the timed auto-commit
    /// toast stayed English in a Russian interface. The two outcomes stay distinguishable, which was
    /// the original reason for returning a sentence rather than a boolean: `media_via_lfs` travels.
    #[must_use]
    pub fn notice(self) -> Option<super::worker::GitNotice> {
        self.committed
            .then_some(super::worker::GitNotice::AutoCommit {
                media_via_lfs: self.media_via_lfs,
                media_skipped: self.media_skipped,
            })
    }
}

/// Whether a status path is one of the operating system's own bookkeeping files.
///
/// A whole-name comparison, so `.DS_Store` in a subfolder is the same answer as `.DS_Store` at the
/// root, while a note that happens to be called `desktop.ini` is still a note — the rule is about
/// the name Finder, Explorer and GNOME each write, and nothing else.
fn is_os_junk_path(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| OS_JUNK_FILES.contains(&name))
}

/// Whether a path is one of the repository's own control files.
///
/// `.gitignore` and `.gitattributes` are not content: Git reads them to decide what the repository
/// *is*. Three rules ask this question — "does this travel through LFS", "may the timer commit it",
/// "does the panel show it beside the notes" — and they must not disagree, so all three ask this one
/// function (ADR-0248).
#[must_use]
pub fn is_repository_control_path(path: &str) -> bool {
    path == GITIGNORE_PATH || path == GIT_ATTRIBUTES_PATH
}

/// Whether a status row is a note the timer always records.
fn is_note_path(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("md"))
}

/// Whether a status row is a JSON configuration file.
///
/// JSON is text configuration, not media (iteration 115, item 4). The Source Control panel already
/// classifies it with the notes (`is_note_or_json` in `ui/window/git.rs`), and the vault's own file
/// is JSON too; treating the rest as media made a default timer skip every imported setting while
/// `vault.json` alone travelled. A picture is still media; a `.json` is not.
fn is_json_path(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("json"))
}

/// Whether a status row is media, and therefore has to travel through Git LFS.
///
/// The rule is a complement, not a list (iteration 104, item 4): everything that is not a note, not
/// JSON configuration and not the vault's own configuration is media. `.gitattributes` and
/// `.gitignore` are the repository's own control files and are exempt for the same reason the
/// mapping exempts them — routing them to LFS breaks a clone before it can read the rule that says
/// so.
///
/// This is the same rule the managed `.gitattributes` block writes, so "is this worth configuring LFS
/// for" and "is this routed to the filter" cannot disagree. `path` is vault-relative and uses `/`,
/// as `git status --porcelain=v2` reports it.
fn is_media_path(path: &str) -> bool {
    !is_note_path(path)
        && !is_json_path(path)
        && path != VAULT_CONFIG_PATH
        && !is_repository_control_path(path)
}

/// Whether the timed auto-commit must leave this path alone.
///
/// Three answers, in order:
///
/// 1. **OS junk is never committed.** [`status_all`] already drops these rows, so no list this
///    function is handed can contain one; the check stays because this is also the scope rule, and a
///    caller that built its own list must get the same answer rather than a second opinion.
/// 2. **Notes, JSON configuration, the vault config, the repository's control files and the trash
///    are always committed.** The control files are `.gitignore` and `.gitattributes`: they are
///    written by the app and they are what makes a clone behave like the vault it came from, so
///    leaving them in the panel forever — the default scope's answer for anything that is not a
///    note — was a bug the reader reported. JSON is configuration by the same argument: an imported
///    `.obsidian/*.json`, a theme or a helper's settings file is what makes the vault behave the way
///    its reader configured it, and a cloned vault that leaves it behind is a different vault. The
///    trash is the other important one: a rescued deletion pairs a note's last version with its
///    removal (iteration 83), and a filter that skipped `.inkvault/` wholesale would quietly undo it.
/// 3. **Everything else follows the scope.** With [`AutoCommitScope::NotesAndConfig`] the timer
///    leaves media — a script, a picture, anything else that is not a note or JSON — in the panel for
///    the reader to commit deliberately. This is the rule that stops a 15-minute timer from folding a
///    40 MB picture into history on its own.
fn auto_commit_keeps(path: &str, scope: AutoCommitScope) -> bool {
    if is_os_junk_path(path) {
        return false;
    }
    if path == VAULT_CONFIG_PATH
        || is_repository_control_path(path)
        || path.starts_with(".inkvault/trash/")
    {
        return true;
    }
    if is_note_path(path) || is_json_path(path) {
        return true;
    }
    scope == AutoCommitScope::NotesConfigAndMedia
}

/// Whether the index holds anything a commit would record.
fn staged_changes_exist(root: &Path) -> Result<bool, String> {
    let mut command = git_command(root);
    command.args(["diff", "--cached", "--quiet", "--exit-code"]);
    let output = run(command)?;
    match output.status.code() {
        Some(1) => Ok(true),
        Some(0) => Ok(false),
        _ => Err(stderr_message(&output)),
    }
}

fn ensure_staged_changes(root: &Path) -> Result<(), String> {
    if staged_changes_exist(root)? {
        Ok(())
    } else {
        Err("There are no staged changes to commit".into())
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

/// The timed auto-commit, end to end: rescue, scope, index probe, commit.
///
/// Returns whether a commit was actually made. `false` is the ordinary answer for a tick that found
/// nothing to record — a status snapshot holding only the app's own bookkeeping, or rows that stage
/// nothing because their bytes already match `HEAD` — and it is a success, not a failure: the reader
/// should not see "nothing to commit" for a timer they did not ask to fire.
///
/// The rescue runs first, because a file deleted outside the app reaches this commit as a plain
/// `Deleted` row and iteration 83 promises it the same outcome an in-app delete gets — its last
/// version extracted into the trash under a reversible name, with the pairing committed so
/// `git log --follow` links the history. The rescue itself leaves **rename pairs** alone (iteration
/// 87, item 12): a deletion whose bytes survive as an untracked file elsewhere is an external rename,
/// and this function's own `git add -A` then stages both halves of it in one invocation, so the
/// commit records the move and the history follows — with no trash copy and no orphaned new file.
pub fn commit_all(
    root: &Path,
    message: &str,
    scope: AutoCommitScope,
) -> Result<CommitOutcome, String> {
    let changes = status_all(root)?;
    // A file deleted outside the app reaches this commit as a plain `Deleted` row. Rescuing it
    // into the trash first (iteration 83) gives the deletion the same outcome an in-app delete
    // gets — the last committed version lands in `.inkvault/trash/` and the history follows —
    // instead of recording a loss whose only copy hides in `git log`.
    let rescued =
        super::trash::rescue_deleted_into_trash(root, &changes, super::trash::now_unix_ms())?;
    // The rescue committed the deletions it handled, so the status this function computed no
    // longer describes the index; refresh it rather than `add`-ing paths that are already gone.
    let changes = if rescued > 0 {
        status_all(root)?
    } else {
        changes
    };
    // The scope decides what the timer may record: notes and the vault config by default, media on
    // request, the trash either way. A snapshot whose every row is out of scope is a tick with
    // nothing to do, and it passes without a commit — the reader's "коммиты у файлов даже когда 0
    // изменений было".
    let changes: Vec<GitChange> = changes
        .into_iter()
        .filter(|change| auto_commit_keeps(&change.path, scope))
        .collect();
    if changes.is_empty() {
        return Ok(CommitOutcome {
            committed: rescued > 0,
            media_via_lfs: false,
            media_skipped: false,
        });
    }
    // Media is the one thing the timer commits only on request, and it is also the one thing that
    // must travel through Git LFS (iteration 104, item 4): the mapping routes every non-note file to
    // the filter, and a commit that cannot honour that leaves the files in the working tree rather
    // than storing them as blobs. Attempted once, when a media commit is actually about to happen —
    // never at startup, never for notes.
    // Read off the *filtered* list, not off the scope: under `NotesAndConfig` the only media that
    // survives is a rescued copy in `.inkvault/trash/`, and that copy is content the reader asked to
    // keep (iteration 83). It therefore needs the LFS mapping exactly like a picture in `media/`.
    let wants_media = changes.iter().any(|change| is_media_path(&change.path));
    let mut extra_paths: Vec<&str> = Vec::new();
    // JSON travels as an ordinary object, so the mapping must exempt it before `git add` reads it.
    // This is the migration for a repository that still carries the pre-iteration-115 block; a
    // repository with no block gets one, and the `.gitattributes` write is committed with the JSON
    // that needed it.
    //
    // The vault's own config is excluded: every earlier managed block already exempted
    // `.inkvault/vault.json`, so a vault.json change alone needs no rewrite and stays the single
    // path in its commit (the regression test at `auto_commit_records_the_vault_config_and_nothing_
    // on_an_idle_tick` pins that). Only a *newly* exempt JSON file pulls the mapping in.
    let json_needs_mapping = changes
        .iter()
        .any(|change| is_json_path(&change.path) && change.path != VAULT_CONFIG_PATH);
    if json_needs_mapping && ensure_managed_attributes(root)? {
        extra_paths.push(GIT_ATTRIBUTES_PATH);
    }
    let mut media_via_lfs = false;
    let mut media_skipped = false;
    if wants_media && !git_lfs_available() {
        media_skipped = true;
    } else if wants_media {
        match ensure_media_lfs(root) {
            Ok(written) => {
                media_via_lfs = true;
                if written {
                    extra_paths.push(GIT_ATTRIBUTES_PATH);
                }
            }
            // The mapping is the point of the feature and writing it is not optional: without it
            // `git add` stores the picture as a blob, which is the behaviour the reader asked to be
            // rid of. The files stay uncommitted and the notice says why.
            Err(_) => media_skipped = true,
        }
    }
    let changes: Vec<GitChange> = if media_skipped {
        changes
            .into_iter()
            .filter(|change| !is_media_path(&change.path))
            .collect()
    } else {
        changes
    };
    if changes.is_empty() && extra_paths.is_empty() {
        return Ok(CommitOutcome {
            committed: rescued > 0,
            media_via_lfs: false,
            media_skipped,
        });
    }
    let mut add = git_command(root);
    add.args(["add", "-A", "--"]);
    for change in &changes {
        add.arg(&change.path);
        if let Some(original) = &change.renamed_from {
            add.arg(original);
        }
    }
    for path in &extra_paths {
        add.arg(path);
    }
    let output = run(add)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    // A row Git reported can still stage nothing — a file rewritten byte for byte, a mode-only
    // difference this platform does not record. Committing then is an empty commit at best and an
    // error the reader did nothing to earn at worst, so the tick ends without one. This is the
    // reader's "файлы, у которых точно нет изменений": `git status` says a path may have changed,
    // the index is the authority on whether it did.
    if !staged_changes_exist(root)? {
        return Ok(CommitOutcome {
            committed: rescued > 0,
            media_via_lfs,
            media_skipped,
        });
    }
    commit_staged(root, message)?;
    Ok(CommitOutcome {
        committed: true,
        media_via_lfs,
        media_skipped,
    })
}

/// Rewrite the managed `.gitattributes` block without asking Git LFS to install itself.
///
/// JSON is committed under the default scope even when Git LFS is absent, so the mapping has to be
/// current before `git add` reads it: an older block's catch-all would route the JSON through a
/// filter process that does not exist, and the add would fail. This writes only the rule; it never
/// runs `git lfs install`, because a picture is what needs the helper and a note's configuration is
/// text.
fn ensure_managed_attributes(root: &Path) -> Result<bool, String> {
    let existing = std::fs::read_to_string(root.join(GIT_ATTRIBUTES_PATH)).unwrap_or_default();
    let managed = managed_attributes(&existing);
    if managed == existing {
        return Ok(false);
    }
    std::fs::write(root.join(GIT_ATTRIBUTES_PATH), managed).map_err(|error| error.to_string())?;
    Ok(true)
}

/// Whether the repository already routes media through Git LFS with the current rule.
///
/// The authority is `.gitattributes`, because that is what Git itself reads: a filter configured in
/// `.git/config` without the attribute does nothing, and an attribute without the filter makes every
/// `git add` fail. The answer is "the managed block is the one this build writes", compared as a
/// whole: an older block listing a few extensions is *not* configured, because the rule is now a
/// complement and the old list would leave every other format stored as a blob.
fn media_lfs_configured(root: &Path) -> bool {
    std::fs::read_to_string(root.join(GIT_ATTRIBUTES_PATH))
        .is_ok_and(|text| managed_attributes(&text) == text)
}

/// Whether `git-lfs` is installed and answers.
///
/// Probed once per process, like the Git executable itself: the answer is asked from the sidebar
/// callout and the Settings row on every frame, and spawning a process per frame to answer "is this
/// the same machine it was a moment ago" is the kind of cost that makes a settings screen feel
/// broken. Installing Git LFS is documented as a restart, which is exactly what a cached answer
/// means.
pub fn git_lfs_available() -> bool {
    fn cell() -> &'static Mutex<Option<bool>> {
        static ANSWER: OnceLock<Mutex<Option<bool>>> = OnceLock::new();
        ANSWER.get_or_init(|| Mutex::new(None))
    }
    let mut guard = cell()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(answer) = *guard {
        return answer;
    }
    let answer = git_program()
        .args(["lfs", "version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success());
    *guard = Some(answer);
    answer
}

/// Makes the repository store media through Git LFS, once.
///
/// `git lfs install --local` writes the clean/smudge filters into the repository's own config (never
/// the reader's global one), and the managed block in `.gitattributes` is what makes Git route the
/// paths to that filter. The block is rewritten as a whole when it differs from [`MEDIA_LFS_PATTERNS`]
/// — that is how an older extension-list block, or a hand-edited one, becomes the complement rule
/// instead of accumulating a second contradictory line. Returns whether anything was written:
/// `false` means the repository already carried this rule, which is the ordinary answer on the
/// second media commit.
fn ensure_media_lfs(root: &Path) -> Result<bool, String> {
    let mut install = git_command(root);
    install.args(["lfs", "install", "--local"]);
    let output = run(install)?;
    if !output.status.success() {
        return Err(stderr_message(&output));
    }
    if media_lfs_configured(root) {
        return Ok(false);
    }
    let existing = std::fs::read_to_string(root.join(GIT_ATTRIBUTES_PATH)).unwrap_or_default();
    std::fs::write(
        root.join(GIT_ATTRIBUTES_PATH),
        managed_attributes(&existing),
    )
    .map_err(|error| error.to_string())?;
    Ok(true)
}

/// `text` with every InkVault-managed `.gitattributes` block replaced by the current rule.
///
/// Pure, so the migration is testable without a repository. Two shapes are recognised:
///
/// * the current block, between [`MEDIA_LFS_MARKER`] and [`MEDIA_LFS_BLOCK_END`];
/// * the older block, which was the marker followed by `*.ext filter=lfs …` lines and had no close
///   marker. It is recognised conservatively — the marker line plus the immediately following lines
///   that the app itself writes — so a reader's own patterns elsewhere in the file are never touched.
///
/// The block is always written last, because the exemptions inside it depend on coming after any
/// pattern the reader wrote:
///
/// ```text
/// * filter=lfs diff=lfs merge=lfs -text
/// *.md !filter !diff !merge text
/// ```
///
/// Anything else in the file keeps its order and its text. A file that has no managed block gains
/// one, separated by a blank line when it already had content.
fn managed_attributes(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();
        if trimmed == MEDIA_LFS_BLOCK_END {
            // A close marker whose open marker was removed by hand. Dropping it keeps the file from
            // growing a second orphan every time this runs.
            index += 1;
            continue;
        }
        if trimmed != MEDIA_LFS_MARKER {
            kept.push(line);
            index += 1;
            continue;
        }
        // A managed block starts here. The two shapes are told apart by the line after the marker:
        // the legacy block is the marker followed by the extension list the old build wrote, while
        // the current one starts with a comment and closes explicitly. A block ends at **its own**
        // close marker — or at the next open marker when it was truncated — never at a close marker
        // further down the file, which belongs to another block. Reading ahead to the next close
        // marker is how a vault carrying both shapes would lose every line between them.
        let legacy = lines
            .get(index + 1)
            .is_some_and(|next| !next.trim().is_empty() && is_app_written_attribute_line(next));
        index += 1;
        if legacy {
            while index < lines.len() && is_app_written_attribute_line(lines[index]) {
                index += 1;
            }
            continue;
        }
        while index < lines.len() {
            let candidate = lines[index].trim();
            if candidate == MEDIA_LFS_BLOCK_END {
                index += 1;
                break;
            }
            if candidate == MEDIA_LFS_MARKER {
                break;
            }
            if !is_current_block_line(lines[index]) {
                // A block that lost its close marker: stop at the first line the app did not write
                // rather than swallowing the rest of the reader's file.
                break;
            }
            index += 1;
        }
    }
    while kept.last().is_some_and(|line| line.trim().is_empty()) {
        kept.pop();
    }
    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push('\n');
        out.push('\n');
    }
    out.push_str(MEDIA_LFS_MARKER);
    out.push('\n');
    out.push_str(
        "# A note and the vault's own configuration stay ordinary Git objects; everything\n",
    );
    out.push_str("# else is media and belongs in the LFS store. The last matching pattern wins.\n");
    for pattern in MEDIA_LFS_PATTERNS {
        out.push_str(pattern);
        out.push('\n');
    }
    out.push_str(MEDIA_LFS_BLOCK_END);
    out.push('\n');
    out
}

/// Whether a line belongs to the current managed block: the marker's own comment lines, the
/// patterns the block writes, or a blank separator.
fn is_current_block_line(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line.starts_with('#') || MEDIA_LFS_PATTERNS.contains(&line)
}

/// Whether a line is one the app itself wrote into the old extension-list block.
fn is_app_written_attribute_line(line: &str) -> bool {
    let line = line.trim();
    if line.is_empty() {
        return true;
    }
    line.ends_with("filter=lfs diff=lfs merge=lfs -text")
        && (line.starts_with("*.") || line.starts_with("* filter=lfs"))
}

/// Prepare the LFS mapping for a staging operation.
///
/// Returns whether `.gitattributes` was written, so the caller can stage it with the media.
///
/// **Media is never staged as an ordinary blob** (iteration 104, item 4). A repository with any
/// `filter=lfs` attribute but no executable would make `git add` fail inside the filter process, so
/// that case is refused with [`GIT_LFS_MISSING_ERROR`] before anything runs, and the window turns the
/// sentinel into one actionable sentence. A repository with no LFS mapping at all is different: the
/// mapping is written here (this is the moment media is about to be committed), and a Git LFS that is
/// genuinely absent cannot store it — so the refusal applies there too, rather than silently
/// downgrading the picture to a blob the reader never asked to keep.
fn ensure_media_lfs_for_paths(root: &Path, paths: &[String]) -> Result<bool, String> {
    if !paths.iter().any(|path| is_media_path(path)) {
        return Ok(false);
    }
    if !git_lfs_available() {
        return Err(GIT_LFS_MISSING_ERROR.into());
    }
    ensure_media_lfs(root)
}

pub fn commit_file(root: &Path, path: &str, message: &str) -> Result<FileStatus, String> {
    let status = status_file(root, path)?;
    if !status.changed {
        return Ok(status);
    }
    if status.ignored && !status.untracked {
        return Err("The active note is ignored by Git".into());
    }
    // A JSON file is committed as an ordinary object even without Git LFS, so an older catch-all
    // block must be brought up to date before `git add` consults it (iteration 115, item 4).
    if is_json_path(path) {
        ensure_managed_attributes(root)?;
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

/// What Git can say about a path's history *before* a rename moves it.
///
/// The rename prompt used to ask one boolean question — does `git log --follow` find anything — and
/// that answer says nothing about the working tree. A tracked file with edits Git has not seen has
/// history *and* cannot be renamed through Git, so the reader chose "rename with Git history" and
/// then got `Git rename failed: The file has uncommitted Git changes` with the rename lost.
///
/// Four states, and an enum rather than a pair of booleans because a caller that forgets one state
/// is a build error instead of a refusal at the wrong moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameHistory {
    /// Tracked, clean, and reachable from a commit: `git mv` plus a rename commit keeps the trail.
    Preserved,
    /// Tracked, but the working tree or the index has changes for it.
    Dirty,
    /// Git has never seen this path.
    Untracked,
    /// Tracked, but no commit is reachable (a shallow or empty repository).
    NoCommits,
    /// The path is matched by `.gitignore` (iteration 109, item 5).
    ///
    /// Checked **before** tracking state on purpose. A file that was committed once and then added
    /// to `.gitignore` is still tracked, so `git mv` would happily carry it — but the reader has just
    /// said this path is not theirs to version, and a rename that silently records a commit for it is
    /// the conflict the task names. The rename therefore happens on disk, and the notice says why
    /// the history stayed behind. See ADR-0240.
    Ignored,
}

impl RenameHistory {
    /// Whether the reader may be offered a history-preserving rename.
    ///
    /// A **dirty** path is offered too (iteration 101, item 6). The preflight used to stop at
    /// `Dirty` and rename on disk without asking, which is the one case where the reader's answer
    /// matters most: the note has history *and* work Git has not seen. Git can still carry it — the
    /// rename commits the note's current content first and moves it immediately afterwards — so the
    /// prompt asks, and the uncommitted work becomes part of the trail instead of being the reason
    /// the trail stops.
    #[must_use]
    pub fn preserves_history(self) -> bool {
        matches!(self, Self::Preserved | Self::Dirty)
    }

    /// Whether Git has to be given the path's current content before it can carry the move.
    ///
    /// True only for [`Self::Dirty`]: `git mv` refuses to move a path whose working tree or index
    /// has changes, and committing them first is what makes the move a rename of the note the
    /// reader is looking at rather than of some older committed version.
    #[must_use]
    pub fn commits_before_move(self) -> bool {
        matches!(self, Self::Dirty)
    }

    /// The reason a rename of this path cannot go through Git, or `None` when it can.
    #[must_use]
    pub fn plain_reason(self) -> Option<PlainRenameReason> {
        match self {
            Self::Preserved => None,
            Self::Dirty => Some(PlainRenameReason::Dirty),
            Self::Untracked => Some(PlainRenameReason::Untracked),
            Self::NoCommits => Some(PlainRenameReason::NoCommits),
            Self::Ignored => Some(PlainRenameReason::Ignored),
        }
    }
}

/// Why a rename happened on disk only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainRenameReason {
    /// The file has changes Git has not committed, so a rename commit would swallow them.
    Dirty,
    /// The file is not in Git yet, so there is no history to carry.
    Untracked,
    /// There is no commit that holds this path.
    NoCommits,
    /// Git was asked and failed anyway (a lock, a race, a hook): the move still happened.
    GitFailed,
    /// The path is in `.gitignore`, so the rename never asked Git to carry it (iteration 109).
    Ignored,
}

impl PlainRenameReason {
    /// The sentence the reader sees. One spelling, so the notice and the log cannot disagree.
    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            Self::Dirty => "it has uncommitted Git changes",
            Self::Untracked => "it is not committed to Git yet",
            Self::NoCommits => "Git has no commit that holds it",
            Self::GitFailed => "Git could not complete the move",
            Self::Ignored => "it is in .gitignore",
        }
    }
}

/// How a rename was performed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenameOutcome {
    /// The move went through Git and a rename commit records it.
    Committed,
    /// The move happened on disk only, for `reason`.
    Plain {
        reason: PlainRenameReason,
        /// The Git error, when there was one. Empty for the states decided before the move.
        detail: String,
    },
}

/// Decide, before anything moves, how this path's rename can be performed.
pub fn rename_history(root: &Path, path: &str) -> Result<RenameHistory, String> {
    // The ignore rule is asked first, and it is the whole answer: a path the reader has excluded
    // from Git must not produce a commit on rename, even when Git already tracks it because it was
    // committed before the rule was added (iteration 109, item 5; ADR-0240).
    if path_is_ignored(root, path)? {
        return Ok(RenameHistory::Ignored);
    }
    let status = status_file(root, path)?;
    if status.untracked {
        return Ok(RenameHistory::Untracked);
    }
    if status.changed {
        return Ok(RenameHistory::Dirty);
    }
    if !has_history(root, path)? {
        return Ok(RenameHistory::NoCommits);
    }
    Ok(RenameHistory::Preserved)
}

/// The filesystem move a rename makes when Git is not carrying it.
///
/// The same operation the vault's own `rename` performs, including the "target already exists"
/// refusal: `fs::rename` would overwrite on Unix, and a rename that silently replaces another note
/// is not a rename.
fn plain_rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let source = root.join(from);
    let target = root.join(to);
    if target.exists() {
        return Err("a file with that name already exists".into());
    }
    std::fs::rename(&source, &target)
        .map_err(|error| format!("could not move {}: {error}", source.display()))
}

/// Performs a rename, preserving history when Git can carry it and moving on disk when it cannot.
///
/// The decision is made before the filesystem is touched, because after a plain rename the old path
/// is gone and `git mv` has nothing to work with. A path that Git cannot carry — untracked, dirty,
/// or without a commit — is renamed anyway: losing the rename is a worse outcome than losing the
/// trail, and the reader is told which one they got.
pub fn rename_file_with_commit(root: &Path, from: &str, to: &str) -> Result<RenameOutcome, String> {
    let history = rename_history(root, from)?;
    if !history.preserves_history() {
        let reason = history
            .plain_reason()
            .expect("a path Git cannot carry has a reason");
        plain_rename(root, from, to)?;
        return Ok(RenameOutcome::Plain {
            reason,
            detail: String::new(),
        });
    }
    if history.commits_before_move() {
        // `git mv` refuses a dirty path, so the note's current content is committed first and the
        // move follows. The commit is the *note's*, named so the reader sees why it exists; a
        // failure here (no identity configured, a hook, a lock) leaves the file where it is, and the
        // rename still happens on disk — losing the rename is worse than losing the trail
        // (ADR-0117).
        let message =
            format!("InkVault: commit uncommitted changes to {from} before renaming to {to}");
        if let Err(detail) = commit_file(root, from, &message) {
            plain_rename(root, from, to)?;
            return Ok(RenameOutcome::Plain {
                reason: PlainRenameReason::GitFailed,
                detail,
            });
        }
    }

    let mut move_command = git_command(root);
    move_command.args(["mv", "--"]);
    move_command.arg(from);
    move_command.arg(to);
    let moved = run(move_command)?;
    if !moved.status.success() {
        // `git mv` refuses for reasons the preflight cannot see (an index lock, a hook, a path Git
        // normalizes differently). The file has not moved, so the rename the reader asked for is
        // still available on disk — and it is what they get.
        let detail = stderr_message(&moved);
        plain_rename(root, from, to).map_err(|error| format!("{detail}\n{error}"))?;
        return Ok(RenameOutcome::Plain {
            reason: PlainRenameReason::GitFailed,
            detail,
        });
    }

    let mut commit = git_command(root);
    commit.args(["commit", "--only", "-m"]);
    // The subject is the one line the history list paints, so it names only the destination. The
    // old path is already the parent of this commit in the trail; repeating it made every rename
    // row too long to scan (iteration 101 amendment, item 1i).
    commit.arg(format!("Rename > {to}"));
    commit.arg("--");
    commit.arg(from);
    commit.arg(to);
    let committed = run(commit)?;
    if committed.status.success() {
        return Ok(RenameOutcome::Committed);
    }

    let commit_error = stderr_message(&committed);
    let mut rollback = git_command(root);
    rollback.args(["mv", "--"]);
    rollback.arg(to);
    rollback.arg(from);
    match run(rollback) {
        Ok(output) if output.status.success() => {
            plain_rename(root, from, to).map_err(|error| {
                format!("{commit_error}\nThe Git rename was rolled back, and {error}")
            })?;
            Ok(RenameOutcome::Plain {
                reason: PlainRenameReason::GitFailed,
                detail: commit_error,
            })
        }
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
    let mut entries = parse::parse_history(&output.stdout)?;
    // `--follow` follows copies as happily as renames, so a note created by pasting another note's
    // text inherits its donor's whole history as soon as it is renamed. A rename consumes its
    // source and a copy leaves it in place, so the copy is where this note's own history begins.
    // One `let` chain rather than two nested `if`s: the second is only meaningful inside the first,
    // and `clippy::collapsible_if` reads the nesting as an unfinished thought (iteration 94 found it
    // red at baseline).
    if let Some(boundary) = copy_boundary(root, path)?
        && let Some(index) = entries.iter().position(|entry| entry.oid == boundary)
    {
        entries.truncate(index + 1);
    }
    Ok(entries)
}

/// The newest commit in which the followed path came into existence as a **copy** of another path.
///
/// Git's `--follow` forces copy detection internally: `-M` alone, `--no-renames` and
/// `diff.renames=false` all still walk into the source of a `C100` entry (measured, not assumed).
/// There is no knob for "renames only", so the chain has to be bounded here instead: Git already
/// names the boundary in the diff, and `--diff-filter=C` reads it back without parsing a second
/// output format.
///
/// `-n1` is enough because the newest copy is the one that created the path as it is now named —
/// anything older is already behind the cut. A commit that renames the note is an `R` entry and is
/// deliberately absent here: that trail is the one we must keep.
fn copy_boundary(root: &Path, path: &str) -> Result<Option<String>, String> {
    let mut command = git_command(root);
    command.args([
        "--no-optional-locks",
        "log",
        "--follow",
        "--find-renames",
        "--find-copies",
        "--diff-filter=C",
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
            return Ok(None);
        }
        // A history listing that already succeeded must not fail because the boundary probe did;
        // the un-bounded chain is the older behaviour and is still better than an empty popup.
        return Ok(None);
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "Git log returned an object name that is not valid UTF-8".to_owned())?;
    let oid = text.trim();
    Ok((!oid.is_empty()).then(|| oid.to_owned()))
}

/// The date of the commit `HEAD` points at, or `None` when the branch has no commits yet
/// (iteration 91, item 3).
///
/// `%cI` is the same strict-ISO form [`history_file`] asks for, so the settings row and the Git
/// history popup paint one format from one formatter (`git_history_date_label`) instead of each
/// inventing its own reading of a Git date.
///
/// A branch with no commits is **not** an error. `git log` exits non-zero on an unborn branch with
/// "does not have any commits yet", and that is a fact the row should state, not a failure to
/// report — the same rule [`history_file`] already follows.
pub fn head_commit(root: &Path) -> Result<Option<String>, String> {
    let mut command = git_command(root);
    command.args(["--no-optional-locks", "log", "-1", "--format=%cI"]);
    let output = run(command)?;
    if !output.status.success() {
        let message = stderr_message(&output);
        if message.contains("does not have any commits yet")
            || message.contains("bad default revision")
        {
            return Ok(None);
        }
        return Err(message);
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "Git log returned a date that is not valid UTF-8".to_owned())?;
    let trimmed = text.trim();
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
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

/// The `/.gitignore` pattern that names exactly `path` at the repository root.
///
/// Root-anchored on purpose: a bare `note.md` would ignore a file of that name in every folder, and
/// the reader right-clicked one row. The leading slash is Git's own syntax for "from the repository
/// root", not an absolute filesystem path.
#[must_use]
pub fn gitignore_pattern(path: &str) -> String {
    let trimmed = path.trim_end_matches('/').replace('\\', "/");
    format!("/{trimmed}")
}

/// Whether Git's own ignore machinery says `path` is ignored.
///
/// Asked of Git rather than re-implemented: the syntax includes globs, negation, nested
/// `.gitignore` files and `core.excludesFile`, and a second implementation would disagree with the
/// first one in exactly the cases that matter.
pub fn path_is_ignored(root: &Path, path: &str) -> Result<bool, String> {
    let mut command = git_command(root);
    // `git_command` exports `GIT_LITERAL_PATHSPECS=1` so no other call treats a note name as a glob.
    // `check-ignore` is the exception: it takes pathnames rather than pathspecs, and Git rejects that
    // mode with `pathspec magic not supported by this command`. Its arguments are already literal,
    // so removing the variable loses nothing.
    command.env_remove("GIT_LITERAL_PATHSPECS");
    // `--no-index` is load-bearing. By default `check-ignore` answers "not ignored" for a path Git
    // tracks, which is precisely the case this feature exists for: the reader added the rule after
    // the file had been committed. The question is "does a pattern match", not "does Git ignore it".
    command.args(["check-ignore", "--no-index", "--quiet", "--"]);
    command.arg(path);
    let output = run(command)?;
    match output.status.code() {
        // 0 = ignored, 1 = not ignored. Any other code is a real failure (a missing repository, a
        // broken config) and is reported rather than read as "not ignored".
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(stderr_message(&output)),
    }
}

/// Every path in `paths` that Git's ignore rules match, asked in one `check-ignore` batch.
///
/// The list includes folders (a rule `build/` matches `build` itself) and every descendant inside
/// an ignored folder, nested `.gitignore` files, globs, negations and `core.excludesFile`. Empty
/// input returns an empty set without launching Git. Exit status 1 means "none matched", not a
/// failure; only an unexpected status or spawn error is reported.
pub fn ignored_paths_for(root: &Path, paths: &[String]) -> Result<HashSet<String>, String> {
    if paths.is_empty() {
        return Ok(HashSet::new());
    }
    let mut command = git_command(root);
    // `check-ignore` takes pathnames, not pathspecs, so the literal-pathspec variable must be off
    // (the same reason `path_is_ignored` removes it).
    command.env_remove("GIT_LITERAL_PATHSPECS");
    command.args(["check-ignore", "--no-index", "-z", "--stdin"]);
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let output = run_with_stdin(command, Some(&input))?;
    match output.status.code() {
        Some(0) | Some(1) => {
            let mut ignored = HashSet::new();
            for entry in output.stdout.split(|byte| *byte == 0) {
                if entry.is_empty() {
                    continue;
                }
                if let Ok(path) = std::str::from_utf8(entry) {
                    ignored.insert(path.to_owned());
                }
            }
            Ok(ignored)
        }
        _ => Err(stderr_message(&output)),
    }
}

/// The paths `.gitignore` names explicitly, as the sidebar's invisible per-path state.
///
/// Only exact path rules are returned: a line containing `*`, `?`, `[` or `!` describes a pattern,
/// not the one row the context menu is about, and the menu's Add/Remove action edits exact rules.
/// Leading `/` is Git's root anchor, not part of the path; a trailing `/` names a folder and is
/// stripped for the same reason. The list is a snapshot of the file, not an answer from
/// `check-ignore`: a broad rule that happens to match a path must not offer to remove a line that
/// is not that path's own (ADR-0239).
#[must_use]
pub fn gitignore_paths(existing: &str) -> Vec<String> {
    existing
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || trimmed.starts_with('#')
                || trimmed.starts_with('!')
                || trimmed.contains(['*', '?', '[', ']'])
            {
                return None;
            }
            let path = trimmed
                .trim_start_matches('/')
                .trim_end_matches('/')
                .replace('\\', "/");
            (!path.is_empty()).then_some(path)
        })
        .collect()
}

/// Read the repository's `.gitignore` and return the paths it names.
///
/// A missing file is an empty list, not an error: a repository can exist before its first ignore
/// rule does, which is also the default state the context menu has to answer "Add" in.
pub fn read_gitignore_paths(root: &Path) -> Result<Vec<String>, String> {
    match std::fs::read_to_string(root.join(GITIGNORE_PATH)) {
        Ok(text) => Ok(gitignore_paths(&text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("could not read .gitignore: {error}")),
    }
}

/// Add or remove the exact root-anchored pattern for `path` in the repository's `.gitignore`.
///
/// Returns whether the file changed. A tracked file is **not** untracked here: `.gitignore` never
/// affects paths Git already knows, so adding a committed file only stops future untracked copies
/// from being picked up. The rename path honours the rule by skipping Git entirely (ADR-0240).
pub fn set_path_ignored(root: &Path, path: &str, ignored: bool) -> Result<bool, String> {
    let file = root.join(GITIGNORE_PATH);
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("could not read .gitignore: {error}")),
    };
    let updated = edit_gitignore(&existing, path, ignored);
    if updated == existing {
        return Ok(false);
    }
    std::fs::write(&file, updated)
        .map_err(|error| format!("could not write .gitignore: {error}"))?;
    Ok(true)
}

/// The pure half of [`set_path_ignored`]: one exact pattern added or removed, every other line kept.
///
/// Removal matches the root-anchored form this function writes, its bare spelling, and the folder
/// spelling with a trailing slash — so a rule a reader typed by hand is removable from the same menu.
/// A broader rule (`media/`, `*.png`) is never touched: it is not this path's row.
#[must_use]
pub fn edit_gitignore(existing: &str, path: &str, ignored: bool) -> String {
    let pattern = gitignore_pattern(path);
    let bare = pattern.trim_start_matches('/').to_owned();
    let folder = format!("{bare}/");
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !(trimmed == pattern || trimmed == bare || trimmed == folder)
        })
        .map(str::to_owned)
        .collect();
    if ignored {
        if lines.iter().any(|line| line.trim() == pattern) {
            return existing.to_owned();
        }
        lines.push(pattern);
    } else if lines.len() == existing.lines().count() {
        // Nothing matched. Return the bytes that were already there rather than normalizing them.
        return existing.to_owned();
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    if lines.is_empty() {
        return String::new();
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// The `.gitignore` block InkVault owns, as it is written to disk.
///
/// Three names, one per operating system's habit: Finder writes `.DS_Store` beside every folder it
/// has looked at, Explorer writes `Thumbs.db` and `desktop.ini`, GNOME writes nothing but a vault can
/// arrive from any of them. The list is [`OS_JUNK_FILES`] — the same names the panel filters — so the
/// file and the filter cannot disagree about what junk is.
fn os_junk_ignore_block() -> String {
    let mut out = String::new();
    out.push_str(OS_JUNK_IGNORE_MARKER);
    out.push('\n');
    out.push_str(OS_JUNK_IGNORE_NOTE);
    out.push('\n');
    for name in OS_JUNK_FILES {
        out.push_str(name);
        out.push('\n');
    }
    out.push_str(OS_JUNK_IGNORE_END);
    out.push('\n');
    out
}

/// Whether a line inside the managed block is one the app wrote.
fn is_os_junk_block_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty() || trimmed.starts_with('#') || OS_JUNK_FILES.contains(&trimmed)
}

/// `text` with its InkVault-managed OS-junk block replaced by the current rule.
///
/// Pure, so the edit is testable without a repository. The block is found by its markers and
/// rewritten as a whole — that is how a rule a reader deleted by hand comes back, and how a build
/// that grows the list stops carrying the old one. Everything outside the block keeps its order and
/// its text.
///
/// A block whose close marker was deleted by hand ends at the first line the app did not write, so
/// the reader's own rules below it are never swallowed. Such a line is then re-emitted *after* the
/// fresh block: it moves, and nothing is lost.
fn managed_ignore(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let trimmed = lines[index].trim();
        if trimmed == OS_JUNK_IGNORE_END {
            // A close marker whose open marker is gone. Dropping it keeps the file from growing a
            // second orphan every time this runs.
            index += 1;
            continue;
        }
        if trimmed != OS_JUNK_IGNORE_MARKER {
            kept.push(lines[index]);
            index += 1;
            continue;
        }
        index += 1;
        while index < lines.len() {
            let candidate = lines[index].trim();
            if candidate == OS_JUNK_IGNORE_END {
                index += 1;
                break;
            }
            if candidate == OS_JUNK_IGNORE_MARKER {
                break;
            }
            if !is_os_junk_block_line(lines[index]) {
                break;
            }
            index += 1;
        }
    }
    while kept.last().is_some_and(|line| line.trim().is_empty()) {
        kept.pop();
    }
    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push('\n');
        out.push('\n');
    }
    out.push_str(&os_junk_ignore_block());
    out
}

/// Write the OS-junk rule into the repository's `.gitignore`, returning whether the file changed.
///
/// Called when a repository is created (the Git worker's `InitRepo`), so a fresh vault carries the
/// rule from its first commit. It is deliberately **not** called on every status pass: the panel's
/// guarantee is the filter in [`status_all`], and a read that rewrites a file the reader may have
/// curated is a surprise, not a service. A vault whose repository predates this build keeps working
/// and gains the rule the first time the reader ignores anything through the sidebar.
pub fn ensure_os_junk_ignored(root: &Path) -> Result<bool, String> {
    let file = root.join(GITIGNORE_PATH);
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("could not read .gitignore: {error}")),
    };
    let updated = managed_ignore(&existing);
    if updated == existing {
        return Ok(false);
    }
    std::fs::write(&file, updated)
        .map_err(|error| format!("could not write .gitignore: {error}"))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{assert_git_ok, git_available, init_repo, temp_repo};
    use super::super::worker::GitNotice;
    use super::*;
    use std::fs;

    /// The ignore editor writes one exact root-anchored rule and leaves every other line alone
    /// (iteration 109, item 5).
    #[test]
    fn a_gitignore_rule_is_root_anchored_and_removed_without_touching_its_neighbours() {
        assert_eq!(gitignore_pattern("media/pic.png"), "/media/pic.png");
        assert_eq!(gitignore_pattern("folder/"), "/folder");

        let added = edit_gitignore("# mine\n*.log\n", "media/pic.png", true);
        assert_eq!(added, "# mine\n*.log\n/media/pic.png\n");
        // Adding it twice is the same file, not a duplicate line.
        assert_eq!(edit_gitignore(&added, "media/pic.png", true), added);

        let removed = edit_gitignore(&added, "media/pic.png", false);
        assert_eq!(removed, "# mine\n*.log\n");
        // A pattern written by hand (without the leading slash) is removable too.
        assert_eq!(
            edit_gitignore("media/pic.png\nkeep.md\n", "media/pic.png", false),
            "keep.md\n"
        );
        // A broader rule that also matches the path is not this row's to delete.
        assert_eq!(
            edit_gitignore("media/\n", "media/pic.png", false),
            "media/\n"
        );
    }

    #[test]
    fn only_exact_gitignore_paths_become_the_invisible_state() {
        let text = "# comment\n/photo.jpg\nnotes/\n*.log\n!keep.log\nplain.md\n";
        assert_eq!(
            gitignore_paths(text),
            vec![
                "photo.jpg".to_owned(),
                "notes".to_owned(),
                "plain.md".to_owned()
            ]
        );
        // A missing file is the default (nothing ignored), not an error.
        let root = temp_repo();
        assert_eq!(read_gitignore_paths(&root).unwrap(), Vec::<String>::new());
    }

    /// Iteration 129, item 4: the dimming set comes from Git's real ignore rules, not from the
    /// exact lines of the root `.gitignore`. An ignored folder and every descendant inside it are
    /// matched, a nested `.gitignore` applies inside its own subtree, and an unrelated file stays
    /// outside the set.
    #[test]
    fn ignored_paths_for_matches_folders_descendants_and_nested_gitignore_rules() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::create_dir_all(root.join("ignored/sub")).expect("ignored folder");
        fs::create_dir_all(root.join("nested")).expect("nested folder");
        fs::write(root.join(".gitignore"), "ignored/\n*.log\n").expect("root ignore");
        fs::write(root.join("nested/.gitignore"), "*.tmp\n").expect("nested ignore");
        for path in [
            "ignored/a.md",
            "ignored/sub/b.md",
            "a.log",
            "nested/c.tmp",
            "nested/keep.md",
            "keep.md",
        ] {
            fs::write(root.join(path), "x").expect("fixture file");
        }
        let paths = [
            "ignored",
            "ignored/a.md",
            "ignored/sub",
            "ignored/sub/b.md",
            "a.log",
            "nested",
            "nested/c.tmp",
            "nested/keep.md",
            "keep.md",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        let ignored = ignored_paths_for(&root, &paths).expect("Git answers check-ignore");
        for expected in [
            "ignored",
            "ignored/a.md",
            "ignored/sub",
            "ignored/sub/b.md",
            "a.log",
            "nested/c.tmp",
        ] {
            assert!(
                ignored.contains(expected),
                "{expected} should be ignored: {ignored:?}"
            );
        }
        for expected in ["nested", "nested/keep.md", "keep.md"] {
            assert!(
                !ignored.contains(expected),
                "{expected} should not be ignored: {ignored:?}"
            );
        }
        assert!(
            ignored_paths_for(&root, &[])
                .expect("empty batch")
                .is_empty(),
            "an empty path list spawns no work and matches nothing"
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// The auto-commit notice is **typed**, not a sentence (iteration 97, item 2a).
    ///
    /// The command used to answer `Some("Committed all Git changes".to_owned())` — interface text in
    /// a module that has no interface — so the timed commit's toast was the one string in the app
    /// that `tr()` never saw and a Russian window said it in English. The value now names what
    /// happened; the window turns that into a sentence in the reader's language.
    #[test]
    fn a_commit_notice_names_what_happened_instead_of_saying_it() {
        let committed = CommitOutcome {
            committed: true,
            media_via_lfs: false,
            media_skipped: false,
        };
        assert_eq!(
            committed.notice(),
            Some(GitNotice::AutoCommit {
                media_via_lfs: false,
                media_skipped: false,
            })
        );
        let lfs = CommitOutcome {
            committed: true,
            media_via_lfs: true,
            media_skipped: false,
        };
        assert_eq!(
            lfs.notice(),
            Some(GitNotice::AutoCommit {
                media_via_lfs: true,
                media_skipped: false,
            })
        );
        // Media in scope without Git LFS is its own outcome (iteration 104, item 4): the notes were
        // committed and the media was left alone, which is a different sentence from both above.
        let skipped = CommitOutcome {
            committed: true,
            media_via_lfs: false,
            media_skipped: true,
        };
        assert_eq!(
            skipped.notice(),
            Some(GitNotice::AutoCommit {
                media_via_lfs: false,
                media_skipped: true,
            })
        );
        // A tick that committed nothing says nothing: the timer fired on its own.
        let nothing = CommitOutcome {
            committed: false,
            media_via_lfs: false,
            media_skipped: false,
        };
        assert_eq!(nothing.notice(), None);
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
        init_repo(&root);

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
        init_repo(&root);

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
        init_repo(&root);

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
    fn an_ignored_note_is_never_renamed_through_git() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

        fs::write(root.join("loose.md"), "ignored body\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "loose.md"]);
        assert_git_ok(&root, &["commit", "-m", "track before the rule"]);
        fs::write(root.join(".gitignore"), "/loose.md\n").expect("write gitignore");
        assert_git_ok(&root, &["add", "--", ".gitignore"]);
        assert_git_ok(&root, &["commit", "-m", "ignore loose"]);

        // Git still tracks the path because it was committed before the rule; the ignore rule must
        // win anyway, or the rename would produce a commit for a file the reader excluded.
        let history = rename_history(&root, "loose.md");
        assert!(
            matches!(history, Ok(RenameHistory::Ignored)),
            "an ignored path must not enter the commit branch: {history:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn git_rename_commits_only_the_rename_and_history_follows_old_path() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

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

    /// The reader's report (iteration 101, item 6): a note with uncommitted changes skipped the
    /// prompt entirely and was renamed on disk, so the one rename that had work worth carrying was
    /// the one Git never got to carry. The current content is committed first, the move follows, and
    /// the reader's paragraph is in the history rather than in the working tree of a lost trail.
    #[test]
    fn a_dirty_note_is_committed_before_it_is_renamed_through_git() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

        fs::write(root.join("draft.md"), "committed body\n").expect("write draft");
        assert_git_ok(&root, &["add", "--", "draft.md"]);
        assert_git_ok(&root, &["commit", "-m", "draft one"]);
        // The reader's unsaved-to-Git work: the working tree is dirty and `git mv` would refuse it.
        fs::write(root.join("draft.md"), "committed body\nsecond paragraph\n").expect("edit draft");

        assert_eq!(
            rename_history(&root, "draft.md").expect("preflight"),
            RenameHistory::Dirty,
            "a tracked path with work Git has not seen"
        );
        assert!(
            RenameHistory::Dirty.preserves_history(),
            "and Git can still carry the rename"
        );

        let outcome = rename_file_with_commit(&root, "draft.md", "final.md").expect("rename");
        assert_eq!(outcome, RenameOutcome::Committed);
        assert!(!root.join("draft.md").exists());
        assert!(root.join("final.md").exists());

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
                .any(|line| line.starts_with('R') && line.contains("\tdraft.md\tfinal.md")),
            "the move must be a rename, not a delete plus an add: {rename_status:?}"
        );

        let history = history_file(&root, "final.md", 20).expect("renamed history");
        let subjects: Vec<&str> = history.iter().map(|entry| entry.subject.as_str()).collect();
        assert_eq!(
            subjects.first().copied(),
            Some("Rename > final.md"),
            "the rename heads the trail: {subjects:?}"
        );
        let saved = history
            .iter()
            .find(|entry| {
                entry
                    .subject
                    .starts_with("InkVault: commit uncommitted changes")
            })
            .expect("the uncommitted content was committed before the move");
        assert_eq!(saved.historical_path, "draft.md");
        assert_eq!(
            read_historical_file(&root, &saved.historical_path, &saved.oid)
                .expect("the saved body"),
            "committed body\nsecond paragraph\n",
            "the reader's paragraph is in the history, before the rename"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// A rename Git cannot carry at all still happens on disk, and says why (ADR-0117).
    #[test]
    fn an_untracked_note_still_renames_on_disk_with_a_reason() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("loose.md"), "never committed\n").expect("write loose");

        assert_eq!(
            rename_history(&root, "loose.md").expect("preflight"),
            RenameHistory::Untracked
        );
        assert!(!RenameHistory::Untracked.preserves_history());
        let outcome = rename_file_with_commit(&root, "loose.md", "kept.md").expect("rename");
        assert_eq!(
            outcome,
            RenameOutcome::Plain {
                reason: PlainRenameReason::Untracked,
                detail: String::new(),
            }
        );
        assert!(!root.join("loose.md").exists());
        assert!(root.join("kept.md").exists());

        let _ = fs::remove_dir_all(root);
    }

    /// Case C5: a repository with **no commit at all**.
    ///
    /// The answer is `Dirty`, not `NoCommits`, and that is deliberate: `git status` reports a staged
    /// file in an empty repository as `A `, and the preflight asks about changes before it asks about
    /// history — because "it has uncommitted Git changes" is advice the reader can act on ("commit
    /// it") and "Git has no commit that holds it" is not.
    ///
    /// `Dirty` is a *history-preserving* state, so the rename commits the note and then moves it. In
    /// an empty repository those are its first two commits, which is the behaviour worth pinning: a
    /// rename never quietly becomes a disk-only move just because the repository is new. `NoCommits`
    /// stays a defensive arm — reachable from `has_history`, not from this preflight — and the test
    /// pins that it still maps to its own sentence rather than being silently dead.
    #[test]
    fn an_empty_repository_renames_through_git_and_its_first_commits_are_the_rename() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("first.md"), "first note\n").expect("write first");
        assert_git_ok(&root, &["add", "--", "first.md"]);

        // The path is tracked (the index holds it) and no commit holds it.
        assert!(
            !has_history(&root, "first.md").expect("history"),
            "an empty repository has no commit that holds the path"
        );
        // …and the preflight answers `Dirty`, because the index change is asked about first.
        assert_eq!(
            rename_history(&root, "first.md").expect("preflight"),
            RenameHistory::Dirty
        );
        assert_eq!(
            RenameHistory::NoCommits.plain_reason(),
            Some(PlainRenameReason::NoCommits),
            "the arm the preflight shadows still maps to its own reason"
        );
        assert_eq!(
            PlainRenameReason::NoCommits.message(),
            "Git has no commit that holds it"
        );

        let outcome = rename_file_with_commit(&root, "first.md", "second.md").expect("rename");
        assert_eq!(outcome, RenameOutcome::Committed);
        assert!(!root.join("first.md").exists());
        assert!(root.join("second.md").exists());

        let count =
            String::from_utf8_lossy(&assert_git_ok(&root, &["rev-list", "--count", "HEAD"]).stdout)
                .trim()
                .to_owned();
        assert_eq!(
            count, "2",
            "the note's own commit and the rename commit, and nothing else"
        );
        let subjects =
            String::from_utf8_lossy(&assert_git_ok(&root, &["log", "--format=%s"]).stdout)
                .to_string();
        assert!(
            subjects.contains("Rename > second.md"),
            "the rename commit is named after its destination: {subjects}"
        );
        assert!(
            subjects.contains("commit uncommitted changes to first.md"),
            "the note's content is committed before the move: {subjects}"
        );
        // `--follow` walks from the new path back through the old one, so the trail is not broken
        // by the very first commit in the repository.
        let followed = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &["log", "--follow", "--format=%s", "--", "second.md"],
            )
            .stdout,
        )
        .to_string();
        assert!(
            followed.contains("commit uncommitted changes to first.md"),
            "the history must follow the rename: {followed}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// The reader's report (iteration 93, item 1): a new note whose body was pasted from an
    /// existing note, committed by the auto-commit and then renamed, showed the donor's whole
    /// history as its own.
    #[test]
    fn a_copied_note_does_not_inherit_the_history_of_its_donor() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

        fs::write(root.join("donor.md"), "one\n").expect("write donor");
        assert_git_ok(&root, &["add", "--", "donor.md"]);
        assert_git_ok(&root, &["commit", "-m", "donor one"]);
        fs::write(root.join("donor.md"), "one\ntwo\n").expect("extend donor");
        assert_git_ok(&root, &["add", "--", "donor.md"]);
        assert_git_ok(&root, &["commit", "-m", "donor two"]);

        // The paste: a brand-new note with the donor's bytes, donor left in place.
        fs::copy(root.join("donor.md"), root.join("Untitled 4.md")).expect("copy note");
        assert_git_ok(&root, &["add", "--", "Untitled 4.md"]);
        assert_git_ok(&root, &["commit", "-m", "InkVault automatic commit"]);
        // The in-app rename, which is the commit that used to drag the donor's trail along.
        rename_file_with_commit(&root, "Untitled 4.md", "obs-93.md").expect("rename");

        let history = history_file(&root, "obs-93.md", 20).expect("copied note history");
        let subjects: Vec<&str> = history.iter().map(|entry| entry.subject.as_str()).collect();
        assert_eq!(
            subjects,
            vec!["Rename > obs-93.md", "InkVault automatic commit"],
            "a copy starts a new history; only the copy commit and what came after belong to it"
        );

        // The donor keeps its own trail — cutting the copy must not be done by stealing it.
        let donor = history_file(&root, "donor.md", 20).expect("donor history");
        let donor_subjects: Vec<&str> = donor.iter().map(|entry| entry.subject.as_str()).collect();
        assert_eq!(donor_subjects, vec!["donor two", "donor one"]);

        let _ = fs::remove_dir_all(root);
    }

    fn commit_count(root: &Path) -> usize {
        let count =
            String::from_utf8_lossy(&assert_git_ok(root, &["rev-list", "--count", "HEAD"]).stdout)
                .trim()
                .to_owned();
        count.parse().expect("commit count")
    }

    /// One timed tick, with the message the timer uses.
    fn auto_commit(root: &Path, scope: AutoCommitScope) -> CommitOutcome {
        commit_all(root, "InkVault automatic commit", scope).expect("auto-commit")
    }

    /// The reader's report: the timed auto-commit produced commits that contained no note — a
    /// `.DS_Store` left by the Finder was enough to fire one.
    ///
    /// The second half is the iteration-109 follow-up: the row must not reach the panel either. It
    /// is filtered in [`status_all`], so the list, the commit and the trash rescue all agree, and
    /// the file stays on the disk where the Finder put it — hidden, not deleted (ADR-0248).
    #[test]
    fn auto_commit_never_records_the_finders_own_files() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::write(root.join(".DS_Store"), b"finder").expect("write finder file");
        // `-f` because a host's global ignore file very often lists `.DS_Store`, and this test is
        // about the app's rule rather than about the reader's ignore file.
        assert_git_ok(&root, &["add", "-A", "-f", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let baseline = commit_count(&root);

        fs::write(root.join(".DS_Store"), b"finder again").expect("rewrite finder file");
        assert!(
            !auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "a tick whose only change is the Finder's bookkeeping must not commit"
        );
        assert_eq!(
            commit_count(&root),
            baseline,
            "the tick must not create a commit at all"
        );
        let rows = status_all(&root).expect("status");
        assert!(
            rows.iter().all(|change| change.path != ".DS_Store"),
            "a tracked, modified `.DS_Store` must not become a panel row: {rows:?}"
        );
        assert!(
            root.join(".DS_Store").exists(),
            "the row is hidden from the panel, not deleted from the disk"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// The panel never lists the operating system's bookkeeping, tracked or not.
    #[test]
    fn os_junk_is_never_a_change_row() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::write(root.join(".DS_Store"), b"finder").expect("write finder file");
        fs::create_dir_all(root.join("notes")).expect("create folder");
        fs::write(root.join("notes/Thumbs.db"), b"thumbs").expect("write thumbs file");

        let rows = status_all(&root).expect("status");
        let paths: Vec<&str> = rows.iter().map(|change| change.path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["note.md"],
            "only the note is a change: junk never becomes a row"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// `.gitignore` is a vault file the reader writes and the timer commits — beside the notes, not
    /// left in the panel forever because it is neither a note nor the vault config.
    #[test]
    fn the_managed_gitignore_is_committed_with_the_notes() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        assert!(
            ensure_os_junk_ignored(&root).expect("write the junk rule"),
            "a repository without a .gitignore gains one"
        );

        let outcome = auto_commit(&root, AutoCommitScope::NotesAndConfig);
        assert!(
            outcome.committed,
            "a note and a .gitignore are work to record"
        );

        let tracked =
            String::from_utf8_lossy(&assert_git_ok(&root, &["ls-files"]).stdout).to_string();
        assert!(
            tracked.lines().any(|line| line == ".gitignore"),
            "the ignore file must be in the commit, not in the working tree: {tracked:?}"
        );
        let rows = status_all(&root).expect("status");
        assert!(
            rows.is_empty(),
            "the tick must leave the repository clean: {rows:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// The managed block is written once and is idempotent; a reader's own rules are not touched.
    #[test]
    fn the_junk_rule_is_written_once_and_keeps_the_readers_lines() {
        let first = managed_ignore("");
        assert!(first.contains(OS_JUNK_IGNORE_MARKER));
        for name in OS_JUNK_FILES {
            assert!(
                first.lines().any(|line| line.trim() == *name),
                "{name} must be named in the block: {first:?}"
            );
        }
        assert_eq!(
            managed_ignore(&first),
            first,
            "a second pass changes nothing"
        );

        let with_rules = managed_ignore("*.log\n/notes/draft.md\n");
        assert!(
            with_rules.starts_with("*.log\n/notes/draft.md\n"),
            "{with_rules:?}"
        );
        assert!(with_rules.contains(OS_JUNK_IGNORE_MARKER));
        assert_eq!(managed_ignore(&with_rules), with_rules);
    }

    /// A rule the reader deleted from the block comes back: the block is the app's, and it is
    /// rewritten as a whole rather than patched.
    #[test]
    fn a_junk_rule_deleted_by_hand_returns() {
        let damaged = format!("{OS_JUNK_IGNORE_MARKER}\n.DS_Store\n{OS_JUNK_IGNORE_END}\n");
        let repaired = managed_ignore(&damaged);
        for name in OS_JUNK_FILES {
            assert!(
                repaired.lines().any(|line| line.trim() == *name),
                "{name} must be back: {repaired:?}"
            );
        }
        assert_eq!(
            block_count(&repaired),
            1,
            "one block, not two: {repaired:?}"
        );
    }

    /// A block that lost its close marker stops at the first line the app did not write, so the
    /// reader's rules below it are moved rather than swallowed.
    #[test]
    fn a_truncated_block_never_eats_the_readers_rules() {
        let truncated = format!("{OS_JUNK_IGNORE_MARKER}\n.DS_Store\n/keep.md\n");
        let repaired = managed_ignore(&truncated);
        assert!(
            repaired.lines().any(|line| line.trim() == "/keep.md"),
            "the reader's rule must survive: {repaired:?}"
        );
        assert_eq!(
            block_count(&repaired),
            1,
            "the block is replaced, not duplicated: {repaired:?}"
        );
    }

    /// How many open markers the text holds.
    ///
    /// A line comparison rather than `matches(..).count()`: the close marker *starts with* the open
    /// marker's text, so a substring count answers two for one block — the assertion would pass on
    /// nothing and fail on the correct file.
    fn block_count(text: &str) -> usize {
        text.lines()
            .filter(|line| line.trim() == OS_JUNK_IGNORE_MARKER)
            .count()
    }

    /// The vault config is content the reader wants in history, and it is also the file the app
    /// rewrites most often — so it has to be committed when it really changed and **not** committed
    /// when the tick finds nothing at all.
    #[test]
    fn auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::create_dir_all(root.join(".inkvault")).expect("create metadata dir");
        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::write(
            root.join(".inkvault/vault.json"),
            "{\"sidebar_visible\":true}\n",
        )
        .expect("write metadata");
        assert_git_ok(&root, &["add", "-A", "-f", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let baseline = commit_count(&root);

        assert!(
            !auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "an idle tick has nothing to record"
        );
        assert_eq!(commit_count(&root), baseline);

        fs::write(
            root.join(".inkvault/vault.json"),
            "{\"sidebar_visible\":false}\n",
        )
        .expect("rewrite metadata");
        assert!(
            auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "the vault config is content and is committed when it changes"
        );
        assert_eq!(commit_count(&root), baseline + 1);
        let committed = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--format=", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert_eq!(committed.trim(), ".inkvault/vault.json");

        let _ = fs::remove_dir_all(root);
    }

    /// Media is the reader's call, and the setting is the only thing that changes it: the same
    /// picture change is left alone under the default scope and committed under the media scope.
    #[test]
    fn auto_commit_leaves_media_alone_until_the_reader_asks_for_it() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::create_dir_all(root.join("media")).expect("create media dir");
        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::write(root.join("media/pic.png"), b"first bytes").expect("write picture");
        assert_git_ok(&root, &["add", "-A", "-f", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let baseline = commit_count(&root);

        fs::write(root.join("media/pic.png"), b"second bytes").expect("rewrite picture");
        assert!(
            !auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "the default scope must leave media for the reader"
        );
        assert_eq!(commit_count(&root), baseline);
        let still_dirty = String::from_utf8_lossy(
            &assert_git_ok(
                &root,
                &["status", "--porcelain=v2", "--untracked-files=all"],
            )
            .stdout,
        )
        .to_string();
        assert!(still_dirty.contains("media/pic.png"));

        assert!(
            auto_commit(&root, AutoCommitScope::NotesConfigAndMedia).committed,
            "the media scope commits the picture"
        );
        assert_eq!(commit_count(&root), baseline + 1);
        let committed = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--format=", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert!(committed.contains("media/pic.png"));

        let _ = fs::remove_dir_all(root);
    }

    /// JSON configuration is committed by the default scope, and it never needs Git LFS.
    ///
    /// The report was "only one JSON is auto-committed": `vault.json` was named explicitly and
    /// every other JSON fell into the media branch, so a vault imported from Obsidian kept its
    /// `.obsidian/*.json` outside history unless the reader committed it by hand — and with LFS
    /// absent the timer could not commit it at all (iteration 115, item 4).
    #[test]
    fn auto_commit_records_json_configuration_without_the_media_scope() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::create_dir_all(root.join(".obsidian")).expect("create obsidian dir");
        fs::create_dir_all(root.join("media")).expect("create media dir");
        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::write(root.join("data.json"), "{\"version\":1}\n").expect("write json");
        fs::write(
            root.join(".obsidian/appearance.json"),
            "{\"theme\":\"dark\"}\n",
        )
        .expect("write obsidian json");
        fs::write(root.join("media/pic.png"), b"first bytes").expect("write picture");
        assert_git_ok(&root, &["add", "-A", "-f", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        let baseline = commit_count(&root);

        fs::write(root.join("data.json"), "{\"version\":2}\n").expect("rewrite json");
        fs::write(
            root.join(".obsidian/appearance.json"),
            "{\"theme\":\"light\"}\n",
        )
        .expect("rewrite obsidian json");
        fs::write(root.join("media/pic.png"), b"second bytes").expect("rewrite picture");

        assert!(
            auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "JSON changes are configuration, so the default scope records them"
        );
        assert_eq!(commit_count(&root), baseline + 1);
        let committed = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--format=", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert!(committed.contains("data.json"), "{committed}");
        assert!(
            committed.contains(".obsidian/appearance.json"),
            "{committed}"
        );
        assert!(
            !committed.contains("media/pic.png"),
            "a picture still waits for the reader's media scope: {committed}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// A vault carrying the pre-iteration-115 mapping gets the JSON exemption before `git add`,
    /// without Git LFS being installed.
    #[test]
    fn a_json_commit_migrates_an_older_gitattributes_block_first() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("data.json"), "{\"version\":1}\n").expect("write json");
        assert_git_ok(&root, &["add", "-A", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        fs::write(
            root.join(GIT_ATTRIBUTES_PATH),
            "# InkVault: media through Git LFS\n\
             * filter=lfs diff=lfs merge=lfs -text\n\
             *.md !filter !diff !merge text\n\
             .inkvault/vault.json !filter !diff !merge text\n\
             .gitattributes !filter !diff !merge text\n\
             .gitignore !filter !diff !merge text\n",
        )
        .expect("write old mapping");
        fs::write(root.join("data.json"), "{\"version\":2}\n").expect("rewrite json");

        assert!(
            auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "the JSON change is committed under the default scope"
        );
        let stored =
            String::from_utf8_lossy(&assert_git_ok(&root, &["show", "HEAD:data.json"]).stdout)
                .to_string();
        assert_eq!(stored, "{\"version\":2}\n", "JSON is an ordinary object");
        let attributes = fs::read_to_string(root.join(GIT_ATTRIBUTES_PATH)).expect("mapping");
        assert!(
            attributes.contains("*.json !filter"),
            "the JSON exemption reached the file Git reads: {attributes:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// How many managed blocks a file carries.
    ///
    /// Compared line by line, not as a substring: the close marker **contains** the open marker's
    /// text, so `text.matches(MEDIA_LFS_MARKER)` counts one block twice and every assertion built on
    /// it passes or fails for the wrong reason.
    fn managed_block_count(text: &str) -> usize {
        text.lines()
            .filter(|line| line.trim() == MEDIA_LFS_MARKER)
            .count()
    }

    /// The mapping is written once, and it is written where Git reads it: the marker in
    /// `.gitattributes` plus `git lfs install --local` in the repository's own config.
    #[test]
    fn media_lfs_is_configured_once_and_only_when_git_lfs_answers() {
        if !git_available() || !git_lfs_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        assert!(!media_lfs_configured(&root));

        assert!(
            ensure_media_lfs(&root).expect("first setup"),
            "first pass writes"
        );
        assert!(media_lfs_configured(&root));
        assert!(
            !ensure_media_lfs(&root).expect("second setup"),
            "a configured repository is not rewritten"
        );
        let attributes = fs::read_to_string(root.join(GIT_ATTRIBUTES_PATH)).expect("read mapping");
        assert_eq!(
            managed_block_count(&attributes),
            1,
            "the managed block must not be duplicated: {attributes:?}"
        );
        assert!(
            attributes.contains("* filter=lfs diff=lfs merge=lfs -text"),
            "every non-note file is media, so the rule is a catch-all: {attributes:?}"
        );
        for exemption in [
            "*.md !filter",
            "*.json !filter",
            ".inkvault/vault.json !filter",
            ".gitattributes !filter",
        ] {
            assert!(
                attributes.contains(exemption),
                "{exemption:?} must be exempt from the catch-all: {attributes:?}"
            );
        }

        // A commit of media through the mapping stores a pointer, not the bytes.
        fs::create_dir_all(root.join("media")).expect("create media dir");
        fs::write(root.join("media/pic.png"), b"picture bytes").expect("write picture");
        assert!(
            auto_commit(&root, AutoCommitScope::NotesConfigAndMedia).committed,
            "the picture is committed"
        );
        let stored =
            String::from_utf8_lossy(&assert_git_ok(&root, &["show", "HEAD:media/pic.png"]).stdout)
                .to_string();
        assert!(
            stored.starts_with("version https://git-lfs"),
            "the blob in history must be an LFS pointer: {stored:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// A note commit writes no LFS mapping. The mapping exists for media, and configuring it while
    /// committing a note would rewrite `.gitattributes` on every ordinary edit (iteration 104,
    /// item 4).
    #[test]
    fn a_note_only_commit_does_not_configure_lfs() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::write(root.join("note.md"), "more content\n").expect("edit note");
        assert!(
            auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "the note is committed"
        );
        assert!(
            !root.join(GIT_ATTRIBUTES_PATH).exists(),
            "a commit that holds no media must not write the LFS mapping"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// The reader's rule (iteration 104, item 4): the only things that stay ordinary Git objects are
    /// notes and the vault's own configuration. A script is therefore media, and under the media
    /// scope it is committed **through LFS**, not as a blob — the extension list this replaced would
    /// have stored it as bytes and reported nothing.
    #[test]
    fn a_non_note_attachment_is_media_and_goes_through_lfs() {
        if !git_available() || !git_lfs_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("helper.py"), "print(1)\n").expect("write script");
        assert_git_ok(&root, &["add", "--", "helper.py"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::write(root.join("helper.py"), "print(2)\n").expect("edit script");
        assert!(
            auto_commit(&root, AutoCommitScope::NotesConfigAndMedia).committed,
            "the script is committed under the media scope"
        );
        let stored =
            String::from_utf8_lossy(&assert_git_ok(&root, &["show", "HEAD:helper.py"]).stdout)
                .to_string();
        assert!(
            stored.starts_with("version https://git-lfs"),
            "anything that is not a note travels through LFS: {stored:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// Media without Git LFS is left in the working tree, and the notes are still committed
    /// (iteration 104, item 4). The alternative — quietly storing the picture as a blob — is the
    /// behaviour the reader asked to be rid of, and failing the whole tick would hold the writing
    /// hostage to a missing helper.
    #[test]
    fn media_without_git_lfs_is_skipped_rather_than_stored_as_a_blob() {
        if git_lfs_available() {
            return;
        }
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        fs::create_dir_all(root.join("media")).expect("create media dir");
        fs::write(root.join("media/pic.png"), b"first bytes").expect("write picture");
        assert_git_ok(&root, &["add", "-A", "-f", "--", "."]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::write(root.join("note.md"), "more content\n").expect("edit note");
        fs::write(root.join("media/pic.png"), b"second bytes").expect("rewrite picture");
        let outcome = auto_commit(&root, AutoCommitScope::NotesConfigAndMedia);
        assert!(outcome.committed, "the note is still committed");
        assert!(outcome.media_skipped, "the picture is reported as skipped");
        assert!(!outcome.media_via_lfs);
        let committed = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--format=", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert!(committed.contains("note.md"));
        assert!(
            !committed.contains("media/pic.png"),
            "media must never be stored as an ordinary blob"
        );

        let _ = fs::remove_dir_all(root);
    }

    /// Iteration 104, item 4: the rule is a complement, and the exemptions come **after** the
    /// catch-all because the last matching pattern wins. Getting the order wrong would route notes to
    /// LFS, which is worse than the incomplete extension list this replaced.
    #[test]
    fn the_media_rule_exempts_notes_and_the_vault_config_after_the_catch_all() {
        let attributes = managed_attributes("");
        let lines: Vec<&str> = attributes
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
            .collect();
        assert_eq!(
            lines.first(),
            Some(&"* filter=lfs diff=lfs merge=lfs -text")
        );
        let note = lines
            .iter()
            .position(|line| line.starts_with("*.md "))
            .expect("a note exemption");
        let config = lines
            .iter()
            .position(|line| line.starts_with(".inkvault/vault.json "))
            .expect("a vault-config exemption");
        assert!(
            note > 0 && config > note,
            "the exemptions come after the \
             catch-all: {lines:?}"
        );
        assert_eq!(
            managed_block_count(&attributes),
            1,
            "the block is written exactly once"
        );
        assert!(attributes.trim_end().ends_with(MEDIA_LFS_BLOCK_END));
    }

    /// An older vault carries the extension-list block with no close marker. The migration replaces
    /// it — a second, narrower block after the catch-all would be ordering the app did not intend —
    /// and leaves every line the reader wrote alone.
    #[test]
    fn an_older_extension_block_is_replaced_without_touching_other_lines() {
        let older = "# the reader's own rule\n*.psd -text\n\n# InkVault: media through Git LFS\n\
*.png filter=lfs diff=lfs merge=lfs -text\n\
*.webp filter=lfs diff=lfs merge=lfs -text\n";
        let rewritten = managed_attributes(older);
        assert!(
            rewritten.contains("# the reader's own rule\n*.psd -text"),
            "{rewritten:?}"
        );
        assert!(
            !rewritten.contains("*.png filter=lfs"),
            "the old extension list must be gone: {rewritten:?}"
        );
        assert_eq!(
            managed_block_count(&rewritten),
            1,
            "migration must not leave a second block"
        );
        assert!(rewritten.contains("* filter=lfs diff=lfs merge=lfs -text"));
    }

    /// A file can carry the old block and the current one at once — a merge, or a reader pasting an
    /// older vault's block back in. Removing the old block must stop at *its own* end: the version
    /// this replaced looked ahead for any close marker in the rest of the file and therefore deleted
    /// every line between the two blocks, the reader's own rules included.
    #[test]
    fn a_legacy_block_before_a_current_one_keeps_the_lines_between_them() {
        let current = managed_attributes("");
        let text = format!(
            "# InkVault: media through Git LFS\n\
             *.png filter=lfs diff=lfs merge=lfs -text\n\
             *.psd -text\n\
             \n\
             {current}"
        );
        let rewritten = managed_attributes(&text);
        assert!(
            rewritten.contains("*.psd -text"),
            "a reader's own rule between two blocks must survive: {rewritten:?}"
        );
        assert!(
            !rewritten.contains("*.png filter=lfs"),
            "the old block's extension list is gone: {rewritten:?}"
        );
        assert_eq!(
            managed_block_count(&rewritten),
            1,
            "the two blocks collapse into one"
        );
    }

    /// Running the setup twice is the ordinary case (every media commit calls it), and it must not
    /// grow the file by one block each time.
    #[test]
    fn the_managed_block_is_idempotent() {
        let once = managed_attributes("");
        let twice = managed_attributes(&once);
        assert_eq!(once, twice);
    }

    /// The media rule as a predicate, which is what staging and the auto-commit both ask.
    #[test]
    fn media_is_everything_that_is_not_a_note_or_json_configuration() {
        for path in [
            "note.md",
            "dir/NOTE.MD",
            ".inkvault/vault.json",
            "data.json",
            ".obsidian/appearance.json",
            "dir/settings.JSON",
        ] {
            assert!(!is_media_path(path), "{path} is not media");
        }
        for path in [
            "media/pic.png",
            "media/clip.webp",
            "media/scan.JPG",
            "helper.py",
            "archive.zip",
            ".inkvault/trash/00000001-pic.png",
        ] {
            assert!(is_media_path(path), "{path} is media");
        }
        // The repository's own control files are exempt because a clone has to be able to read the
        // rule before LFS is installed.
        for path in [".gitattributes", ".gitignore"] {
            assert!(
                !is_media_path(path),
                "{path} is repository control, not media"
            );
        }
    }

    /// The trash is content, not bookkeeping: iteration 83 promised that a rescued deletion lands in
    /// the history, and a filter that skipped everything under `.inkvault/` would quietly undo it.
    /// A rescued *picture* is the case that makes "notes only" wrong — the copy travels whatever its
    /// extension, because the reader chose to delete it and the version has to survive.
    #[test]
    fn auto_commit_still_commits_a_copy_that_lives_in_the_trash() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        fs::create_dir_all(root.join(".inkvault/trash")).expect("create trash");
        fs::write(
            root.join(".inkvault/trash/00000001790000000000-note.md"),
            "content\n",
        )
        .expect("write trashed note copy");
        fs::write(
            root.join(".inkvault/trash/00000001790000000001-pic.png"),
            b"picture bytes",
        )
        .expect("write trashed picture copy");
        assert!(
            auto_commit(&root, AutoCommitScope::NotesAndConfig).committed,
            "the copies are committed even with media out of scope"
        );
        let committed = String::from_utf8_lossy(
            &assert_git_ok(&root, &["show", "--format=", "--name-only", "HEAD"]).stdout,
        )
        .to_string();
        assert!(
            committed.contains(".inkvault/trash/00000001790000000000-note.md"),
            "a rescued note always travels: {committed:?}"
        );
        // The rescued picture is media, so it travels only when Git LFS can store it (iteration 104,
        // item 4). Without LFS it stays in the working tree — it is not lost, it is uncommitted — and
        // it is never recorded as an ordinary blob.
        assert_eq!(
            committed.contains(".inkvault/trash/00000001790000000001-pic.png"),
            git_lfs_available(),
            "the rescued picture follows the LFS rule: {committed:?}"
        );

        let _ = fs::remove_dir_all(root);
    }

    // ---- The repository probe's classification (iteration 90, item 2) ----

    /// The reported defect: with the home folder as a Git worktree (a dotfiles repository, or a
    /// stray `git init`), every vault below it answered `InheritedRepository` and one-click Git was
    /// disabled everywhere. A home-level repository is a container, not the vault's project.
    #[test]
    fn a_repository_at_the_home_directory_is_not_the_vault_repository() {
        let home = Path::new("/users/reader");
        let vault = home.join("Documents/Notes");
        assert_eq!(
            classify_repository(&vault, home, home.to_path_buf(), Some(home)),
            GitRepoState::NotRepository
        );
    }

    /// A project that genuinely encloses the vault is still an inherited repository: initializing a
    /// nested one would be surprising, and committing through the parent would touch files outside
    /// the vault.
    #[test]
    fn a_project_repository_above_the_vault_is_still_inherited() {
        let home = Path::new("/users/reader");
        let project = home.join("code/notes-project");
        let vault = project.join("vault");
        assert_eq!(
            classify_repository(&vault, &project, project.clone(), Some(home)),
            GitRepoState::InheritedRepository {
                top_level: project.clone()
            }
        );
    }

    #[test]
    fn the_vault_own_repository_is_ready_and_a_foreign_root_is_an_error() {
        let vault = Path::new("/users/reader/Notes");
        assert_eq!(
            classify_repository(vault, vault, vault.to_path_buf(), None),
            GitRepoState::Ready
        );
        assert!(matches!(
            classify_repository(
                vault,
                Path::new("/elsewhere"),
                PathBuf::from("/elsewhere"),
                None
            ),
            GitRepoState::Error(_)
        ));
    }

    /// One constructor starts Git, and it hides the console. The reader's startup terminal window
    /// was `probe_repo`'s `git --version`, which was the one launch that did not go through it.
    ///
    /// Since iteration 92 the program name is a *resolved path* rather than a literal, so the guard
    /// counts the process launches instead of the string `"git"`: the constructor and the lookup
    /// probe are the only two, and both must hide the console.
    #[test]
    fn every_git_launch_goes_through_the_console_hiding_constructor() {
        let source = include_str!("command.rs");
        // Only the production half: this test mentions `Command::new(` itself, and counting the
        // literal it is written with would make the guard answer to its own source.
        let production = source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_else(|| panic!("command.rs has a production half"));
        // Both production calls pass the resolved program, and the older `Command::new("git")`
        // survives only in the module comment above.
        let launches = production.matches("Command::new(program)").count();
        assert_eq!(
            launches, 2,
            "Git is started in exactly two places -- the constructor and the version probe -- \
             because a third is a launch that can forget CREATE_NO_WINDOW and flash a console window \
             on Windows"
        );
        for function in [
            "fn git_program() -> Command {",
            "fn probe_git_version(program: &Path) -> bool {",
        ] {
            let body = source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\n}\n").next())
                .unwrap_or_else(|| panic!("{function} has a body"));
            assert!(
                body.contains("hide_console_window"),
                "{function} must hide the console window"
            );
        }
    }

    // ---- The Git executable lookup (iteration 92, item 1) ----

    fn search(override_program: Option<&str>, directories: &[&str]) -> GitSearch {
        GitSearch {
            override_program: override_program.map(PathBuf::from),
            directories: directories.iter().map(PathBuf::from).collect(),
        }
    }

    /// A reader who names their own Git means it. The override is asked first, before the PATH
    /// answer and before every desktop-install directory.
    #[test]
    fn an_explicit_git_override_is_asked_before_the_path() {
        let candidates = candidate_programs(&search(
            Some("D:/tools/git/cmd/git.exe"),
            &["/usr/bin", "/opt/homebrew/bin"],
        ));
        assert_eq!(
            candidates
                .first()
                .map(|path| path.to_string_lossy().into_owned()),
            Some("D:/tools/git/cmd/git.exe".to_owned())
        );
        assert_eq!(candidates.get(1), Some(&PathBuf::from(GIT_PROGRAM_NAME)));
    }

    /// The macOS GUI case, stated as a test: a launch whose PATH has no Homebrew still finds the
    /// Homebrew Git, because the desktop directories are candidates in their own right.
    #[test]
    fn a_desktop_install_is_a_candidate_without_a_path_entry() {
        // The candidate carries this platform's executable name, so the expectation is built with
        // the same join rather than with a literal that only holds on one host.
        let homebrew = PathBuf::from("/opt/homebrew/bin").join(git_executable_name());
        let candidates = candidate_programs(&search(None, &["/opt/homebrew/bin"]));
        assert_eq!(candidates, vec![PathBuf::from(GIT_PROGRAM_NAME), homebrew]);

        let program_files = PathBuf::from("C:/Program Files/Git/cmd").join(git_executable_name());
        let windows = candidate_programs(&GitSearch {
            override_program: None,
            directories: vec![PathBuf::from("C:/Program Files/Git/cmd")],
        });
        assert!(windows.contains(&program_files));
    }

    /// Iteration 104, item 4: the field report, stated as a test. A GUI-launched app has a Git but
    /// its child `PATH` is LaunchServices' four directories, so `git lfs` — a subcommand looked up
    /// through the child's `PATH` — is not found. The resolved executable's own directory is
    /// therefore the first entry of every Git child's `PATH`, and the inherited entries follow in
    /// their own order.
    #[test]
    fn a_git_child_finds_git_lfs_next_to_the_git_that_was_resolved() {
        let git = PathBuf::from("/opt/homebrew/bin").join(git_executable_name());
        let directories = git_search_directories(&GitBinary::Found(git));
        assert_eq!(
            directories.first(),
            Some(&PathBuf::from("/opt/homebrew/bin"))
        );

        // The separator belongs to the host: a literal `:` is one entry on Windows, which is what
        // made this test pass on Unix and fail there (iteration 119, the Windows CI job).
        let separator = if cfg!(windows) { ";" } else { ":" };
        let inherited = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"].join(separator);
        let path = child_search_path(Some(std::ffi::OsStr::new(&inherited)), &directories);
        let entries: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert_eq!(entries.first(), Some(&PathBuf::from("/opt/homebrew/bin")));
        assert!(entries.contains(&PathBuf::from("/usr/bin")));
        assert!(entries.contains(&PathBuf::from("/bin")));
    }

    /// The same directory twice is one entry, and an empty `PATH` element — which means "the
    /// current directory" — is never passed on to Git.
    #[test]
    fn the_child_path_is_deduplicated_and_drops_empty_entries() {
        let separator = if cfg!(windows) { ";" } else { ":" };
        let inherited = format!("/usr/bin{separator}{separator}/usr/bin");
        let path = child_search_path(
            Some(std::ffi::OsStr::new(&inherited)),
            &[
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/bin"),
            ],
        );
        let entries: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert_eq!(
            entries,
            vec![
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/bin")
            ]
        );
    }

    /// A host with no Git at all still gets a usable child environment: the extra entries are the
    /// only contribution, and an empty `PATH` stays empty rather than becoming a lone separator.
    #[test]
    fn a_missing_git_leaves_the_inherited_path_in_place() {
        let directories = git_search_directories(&GitBinary::Missing {
            searched: vec!["git".to_owned()],
        });
        let path = child_search_path(Some(std::ffi::OsStr::new("/usr/bin:/bin")), &directories);
        let entries: Vec<PathBuf> = std::env::split_paths(&path).collect();
        let inherited: Vec<PathBuf> =
            std::env::split_paths(std::ffi::OsStr::new("/usr/bin:/bin")).collect();
        for entry in inherited {
            assert!(entries.contains(&entry));
        }
    }

    /// A candidate that does not answer is left behind and the next one is asked; the answer is a
    /// path, not "the first name that looked plausible".
    #[test]
    fn the_first_candidate_that_answers_version_is_the_one_used() {
        let search = search(None, &["/usr/bin", "/opt/homebrew/bin"]);
        let homebrew = PathBuf::from("/opt/homebrew/bin").join(git_executable_name());
        let answer = resolve_git_binary(&search, |program| program == homebrew.as_path());
        assert_eq!(answer, GitBinary::Found(homebrew));
    }

    /// Nothing at all is a *state* the window can explain, and the diagnosis names what was tried —
    /// "Git unavailable" with no candidates is the message that made this defect hard to report.
    #[test]
    fn no_answer_is_missing_with_the_searched_candidates_and_install_guidance() {
        let answer = resolve_git_binary(&search(None, &["/opt/homebrew/bin"]), |_| false);
        match &answer {
            GitBinary::Missing { searched } => {
                assert_eq!(searched.len(), 2, "the PATH name and the directory");
                assert!(searched[0] == GIT_PROGRAM_NAME);
            }
            other => panic!("expected a missing answer, got {other:?}"),
        }
        let guidance = git_missing_guidance();
        let lfs_guidance = git_lfs_missing_guidance();
        assert!(
            lfs_guidance.contains("git-lfs") || lfs_guidance.contains("git lfs"),
            "{lfs_guidance}"
        );
        assert!(
            lfs_guidance.contains("restart"),
            "the answer is cached per process, so the remedy must say restart: {lfs_guidance}"
        );
        assert!(git_lfs_download_url().starts_with("https://"));
        assert!(
            guidance.contains("Git is not installed"),
            "the alert has to say what is missing: {guidance}"
        );
        assert!(
            guidance.contains("restart InkVault"),
            "and what the reader can do about it: {guidance}"
        );
        assert!(git_download_url().starts_with("https://"));
    }

    /// The probe must not adopt a program that is merely *called* git. A wrapper that prints an
    /// error and exits zero, or a directory on PATH, would otherwise become "Git" and fail on the
    /// first real command.
    #[test]
    fn the_version_probe_rejects_a_program_whose_first_line_is_not_gits() {
        let source = include_str!("command.rs");
        let probe = source
            .split("fn probe_git_version(program: &Path) -> bool {")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("the probe has a body");
        assert!(
            probe.contains("starts_with(\"git version\")"),
            "the exit status alone is not an identity: the first line has to be Git's own"
        );
    }

    /// A machine without Git answers the probe without spawning anything: the answer is cached, and
    /// `probe_repo` reads it before it builds a command. This is the "does not launch a program that
    /// does not exist on every keystroke" half of the fix.
    #[test]
    fn the_missing_answer_is_cached_so_a_probe_does_not_spawn_again() {
        let source = include_str!("command.rs");
        let probe = source
            .split("pub fn probe_repo(root: &Path) -> GitRepoState {")
            .nth(1)
            .and_then(|rest| rest.split("\n\n    let mut command").next())
            .expect("probe_repo has a body");
        assert!(
            probe.contains("GitBinary::Missing") && probe.contains("GitRepoState::Missing"),
            "probe_repo must answer the missing state before it builds a command"
        );
    }

    #[test]
    fn staged_changes_exist_answers_false_when_the_index_matches_head() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("note.md"), "content\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        assert!(!staged_changes_exist(&root).expect("probe index"));

        fs::write(root.join("note.md"), "changed\n").expect("edit note");
        assert_git_ok(&root, &["add", "--", "note.md"]);
        assert!(staged_changes_exist(&root).expect("probe staged index"));

        let _ = fs::remove_dir_all(root);
    }
}

#[cfg(test)]
mod rename_staging_tests {
    use super::super::test_support::{assert_git_ok, git_available, init_repo, temp_repo};
    use super::*;
    use std::fs;

    /// Iteration 106, item 2: the section's bulk `+` stages both halves of a rename, so the following
    /// manual commit records `R100 old → new` and `git log --follow` walks through the move.
    ///
    /// Before this, `set_all_staged` passed the destination alone to `git add -A --`: the commit held
    /// only the new file, the old path stayed deleted-but-unstaged, and the history stopped at the
    /// move. The per-row control already expanded the pair; only the bulk one did not.
    #[test]
    fn staging_a_whole_section_commits_a_rename_and_the_history_follows() {
        if !git_available() {
            return;
        }
        let root = temp_repo();
        init_repo(&root);

        fs::write(root.join("old.md"), "renamed note\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "old.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);

        // A move inside the repository, the way a file manager leaves it: the old path is gone and
        // the new one holds the same bytes.
        fs::create_dir_all(root.join("folder")).expect("create folder");
        fs::rename(root.join("old.md"), root.join("folder/new.md")).expect("move the note");
        // Git reports a filesystem move as two rows, not one: rename detection pairs an index entry
        // with a working-tree entry, and an untracked file is neither. This is the state the reader's
        // sidebar shows after a move, and the reason the two halves have to travel together.
        let moved = status_all(&root).expect("status after the move");
        assert!(
            moved
                .iter()
                .any(|change| change.path == "old.md" && !change.untracked),
            "the move leaves a deletion: {moved:?}"
        );
        let created = moved
            .iter()
            .find(|change| change.path == "folder/new.md")
            .expect("the move leaves an untracked file");
        assert!(created.untracked && created.renamed_from.is_none());

        // What the sidebar's section header sends: the destination path alone.
        set_all_staged(&root, &["folder/new.md".to_owned()], true).expect("stage the section");
        commit_staged(&root, "move the note").expect("commit the move");

        let followed_output = assert_git_ok(
            &root,
            &["log", "--follow", "--format=%s", "--", "folder/new.md"],
        );
        let followed = String::from_utf8_lossy(&followed_output.stdout);
        assert!(
            followed.contains("baseline"),
            "the rename's history must reach its old name: {followed:?}"
        );

        let name_status_output = assert_git_ok(
            &root,
            &["log", "-1", "--name-status", "-M", "--format=", "--"],
        );
        let name_status = String::from_utf8_lossy(&name_status_output.stdout);
        assert!(
            name_status.contains("R100"),
            "the commit must record a rename, not an addition: {name_status:?}"
        );

        let status =
            String::from_utf8_lossy(&assert_git_ok(&root, &["status", "--porcelain"]).stdout)
                .into_owned();
        assert!(
            status.trim().is_empty(),
            "the move must leave no half behind: {status:?}"
        );
    }
}

#[cfg(test)]
mod rename_autocommit_tests {
    use super::super::test_support::{assert_git_ok, git_available, init_repo, temp_repo};
    use super::*;
    use std::{fs, path::PathBuf};

    /// A repository with one committed note, moved on the disk the way a file manager leaves it.
    fn moved_note() -> Option<PathBuf> {
        if !git_available() {
            return None;
        }
        let root = temp_repo();
        init_repo(&root);
        fs::write(root.join("old.md"), "moved note\n").expect("write note");
        assert_git_ok(&root, &["add", "--", "old.md"]);
        assert_git_ok(&root, &["commit", "-m", "baseline"]);
        fs::create_dir_all(root.join("folder")).expect("create folder");
        fs::rename(root.join("old.md"), root.join("folder/new.md")).expect("move the note");
        Some(root)
    }

    /// The claim, checked: the auto-commit stages a filesystem move with one `git add -A`, so the
    /// timer records a rename and `git log --follow` walks through it.
    #[test]
    fn the_auto_commit_records_an_external_move_as_a_rename() {
        let Some(root) = moved_note() else {
            return;
        };
        let outcome =
            commit_all(&root, "auto", AutoCommitScope::NotesAndConfig).expect("auto commit");
        assert!(outcome.committed, "a move is something to commit");
        assert_recorded_rename(&root);
    }

    /// And the sidebar's per-file control reaches the same commit: staging one half stages the pair.
    #[test]
    fn staging_only_the_deleted_half_still_records_a_rename() {
        let Some(root) = moved_note() else {
            return;
        };
        set_staged(&root, "old.md", true).expect("stage the deletion");
        commit_staged(&root, "move the note").expect("commit the move");
        assert_recorded_rename(&root);
    }

    fn assert_recorded_rename(root: &std::path::Path) {
        let followed_output = assert_git_ok(
            root,
            &["log", "--follow", "--format=%s", "--", "folder/new.md"],
        );
        let followed = String::from_utf8_lossy(&followed_output.stdout).into_owned();
        assert!(
            followed.contains("baseline"),
            "the history must reach the old name: {followed:?}"
        );
        let name_status_output =
            assert_git_ok(root, &["log", "-1", "--name-status", "-M", "--format="]);
        let name_status = String::from_utf8_lossy(&name_status_output.stdout).into_owned();
        assert!(
            name_status.contains("R100"),
            "the commit must record a rename, not an addition: {name_status:?}"
        );
        let status_output = assert_git_ok(root, &["status", "--porcelain"]);
        let status = String::from_utf8_lossy(&status_output.stdout).into_owned();
        assert!(
            status.trim().is_empty(),
            "the move must leave no half behind: {status:?}"
        );
    }
}
