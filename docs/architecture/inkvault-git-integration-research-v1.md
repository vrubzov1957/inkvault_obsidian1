# InkVault Git integration research v1

Status: research / implementation design for a later iteration  
Date: 2026-09-04  
Scope: local vault Git initialization, file-scoped change indication, commit, history preview, and non-committing restore

## 1. Decision summary

For the first Git-capable InkVault milestone, use the **system Git CLI behind one serialized background worker**, not `libgit2`, `git2`, or a custom Git implementation.

This is the smallest architecture that fits the current repository:

- no new Rust dependency is required;
- Git semantics remain those of the user's installed Git;
- all process execution stays off the GPUI thread;
- the existing `WorkspaceWindow` generation/stale-result patterns can protect navigation from delayed results;
- save/conflict behavior remains owned by the current document/save subsystem instead of being bypassed by Git commands;
- the implementation can later be replaced by a library without changing the UI/domain contracts if the process boundary is kept behind a narrow service API.

The first implementation should deliberately be **file-scoped**. It should not attempt to become a general Git client, stage arbitrary repositories, manage branches/remotes, rebase, merge, or resolve repository conflicts.

## 2. Product behavior to implement later

### 2.1 Repository discovery and initialization

At vault startup, asynchronously inspect the vault root.

States:

1. `Unavailable` — Git executable cannot be launched.
2. `NotRepository` — the vault root itself is not Git-initialized.
3. `InheritedRepository` — a parent directory is a Git worktree but the vault root has no own repository metadata.
4. `Ready` — vault root belongs to the expected repository/worktree and normal commands succeed.
5. `Busy` — repository operation is running.
6. `Error` — Git exists, but repository state is unsupported or a command failed.

When the state is `NotRepository`, the bottom of the file tree may show the requested unobtrusive callout: **“Initialize Git for this vault?”** with an action. Once initialization succeeds and the repository is healthy, the callout disappears.

Do **not** silently run `git init`. The user action should be explicit. Git documents `git init` as creating repository metadata and notes that re-running it in an existing repository is safe. The command also supports `--initial-branch=<name>`.

Recommended command for a newly initialized vault:

```text
git -C <vault-root> init --initial-branch=main
```

If `init.defaultBranch` should be respected instead, omit `--initial-branch`; this should be a product decision rather than accidental behavior.

Do not automatically make an initial commit in the first milestone.

### 2.2 Parent-repository safety

A vault nested inside a larger repository is ambiguous. Initializing another `.git` directory inside it may be surprising, while treating the whole parent repository as the vault repository means InkVault could affect unrelated files.

Therefore:

- first resolve the repository top-level with a read-only command;
- if the top-level equals the vault root, state is `Ready`;
- if the top-level is an ancestor of the vault root, state is `InheritedRepository`;
- in `InheritedRepository`, do not auto-initialize a nested repository and do not expose one-click commit until the user explicitly chooses a policy in a future settings flow.

This keeps the first implementation conservative.

### 2.3 Change state on file navigation

Navigation must never wait for Git.

When the active file changes, issue a background status request keyed by:

- vault instance/generation;
- relative file path;
- active document identity;
- document revision at dispatch time;
- a monotonically increasing Git request generation.

Recommended read-only command shape:

```text
git -C <vault-root> --no-optional-locks status --porcelain=v2 -z --untracked-files=all -- <relative-path>
```

Use argument arrays directly through `std::process::Command`; never construct a shell command string. Set `GIT_LITERAL_PATHSPECS=1` for every request that receives a vault-relative path from InkVault: `--` stops option parsing, but it does not disable Git pathspec glob/magic rules. Also set `GIT_TERMINAL_PROMPT=0` so a background operation cannot block the app waiting for terminal credentials.

Git's porcelain formats are intended for programmatic parsing; `-z` avoids quoting/escaping ambiguities in pathnames. Porcelain v2 gives enough structure for tracked, untracked, renamed, staged, and unstaged states.

When a result returns, discard it if the vault, active path, document identity, or request generation no longer matches. If the in-memory editor revision changed since dispatch, either discard and reschedule or keep the result as “disk status stale”; do not show a clean state as authoritative for newer in-memory contents.

The requested blue **Commit** button at the far right of the file header should appear only when the active file is known to differ from `HEAD` (or is untracked and eligible). Unknown/error/busy must not be presented as clean.

### 2.4 Save boundary before commit

Git must operate on durable file contents, not a newer unsaved editor buffer.

One-click commit therefore has this sequence:

1. Capture active `DocumentId`, path, and revision.
2. If the document is dirty, queue the existing explicit/flush save path.
3. Abort on `Conflict`, `Missing`, or save failure.
4. After successful save, re-check that the document still points to the same path and no newer edit arrived.
5. Run a fresh file-scoped Git status.
6. Only then run the commit operation.

This mirrors the repository's existing close/vault-switch safety model instead of creating a second persistence path.

### 2.5 File-scoped commit semantics

The first milestone should not commit unrelated staged files.

For an already tracked file, Git supports path-limited commit behavior. The documentation for `git commit --only` states that paths supplied on the command line are committed from the working tree while changes staged for other paths are disregarded for that commit.

Recommended tracked-file command shape (with `GIT_LITERAL_PATHSPECS=1` in the subprocess environment):

```text
git -C <vault-root> commit --only -m <message> -- <relative-path>
```

Important caveat: Git also documents that the specified path contents become staged in the index as part of this operation. The Git worker must therefore serialize mutating operations and perform a post-commit status refresh. Do not run `git add`, commit, restore, or another index-mutating operation concurrently.

For an untracked file, do not call `commit --only` directly. The Iteration 6 command-line spike on the available Git 2.47.3 confirmed that direct `git commit --only -- <untracked-path>` fails with `pathspec ... did not match any file(s) known to git`. A pragmatic small-team policy is:

1. confirm the path is truly untracked from fresh porcelain-v2 status;
2. run `git add --intent-to-add -- <relative-path>` with literal pathspecs, which makes the path known to Git without staging the full file contents;
3. run the same `git commit --only -m <message> -- <relative-path>` command; Git then records the current working-tree contents of that one path;
4. on commit failure, best-effort `git reset -- <relative-path>` to remove the temporary intent-to-add entry, and surface a recovery warning if that cleanup itself fails.

The spike confirmed that the intent-to-add + `commit --only` sequence commits the new file successfully. It also confirmed that a tracked-file `commit --only` records only the named active file while an unrelated staged file remains staged afterward. Before shipping, add temp-repository tests for the same guarantee with the untracked/intent-to-add path, hook failure cleanup, unusual UTF-8/path characters, and an unborn `HEAD`.

Do not use `git commit -a`: it broadens scope beyond the active note.

### 2.6 Commit message

For a small first version, a deterministic default such as:

```text
Update <note title>
```

is adequate, with a later compact edit field if desired. Do not synthesize long AI messages or inspect unrelated files.

If Git reports missing `user.name`/`user.email`, show the error in the UI and leave repository state untouched. Do not write global Git configuration automatically.

## 3. History popup

The requested blue circular-back/history icon can live beside the Commit button in the editor header. It should be present when Git is `Ready`, independent of whether the file is currently dirty.

Opening the popup triggers a background, file-scoped history request. A pragmatic command can combine stable metadata with line statistics. Run it with `GIT_LITERAL_PATHSPECS=1` in the subprocess environment:

```text
git -C <vault-root> log --follow --date=iso-strict --format=<machine-delimited-format> --numstat -z -- <relative-path>
```

Useful fields:

- full object id `%H`;
- strict ISO committer timestamp `%cI`;
- subject `%s`;
- `--numstat` added/deleted line counts.

Git documents `%cI` as strict ISO 8601 committer date, `--numstat` as a machine-friendly numeric diff-stat format, and `-z` as disabling pathname munging for raw/numstat output. `--follow` can continue a single file's history across renames, though Git documents limitations on non-linear history.

UI row for the requested MVP:

- date + local time;
- optional short subject;
- `+N` / `-N` line counts;
- selected/current preview state;
- “play/restore” control.

Cap the initial result (for example 100 commits), with pagination/load-more later. A vault with years of history must not synchronously allocate/render the entire log.

## 4. Historical content preview

### 4.1 Do not replace the live document

History preview should be an **ephemeral read-only projection**, not a mutation of the active `Document` and not a checkout of the working tree.

Proposed app state:

```text
HistoricalPreview {
    document_id,
    relative_path,
    commit_oid,
    source,
    display_map / render revision,
}
```

When a history row is selected:

1. background worker obtains the blob for that commit/path;
2. result is generation-checked;
3. editor rendering switches to the historical source;
4. text editing, paste/cut, formatting commands, autosave, and conflict resolution actions are disabled;
5. a clear read-only/history indication appears in the header.

The live document remains loaded and untouched underneath.

Git supports the `<tree-ish>:<path>` object syntax; `git show <commit>:<path>` can return file contents at a commit. Rename history complicates the path: the historical path may differ from the current one. The history parser should therefore retain path-at-commit information, or the first implementation can explicitly limit preview-across-rename until that mapping is implemented correctly.

Do not use `git checkout`/`git restore` merely to preview: that would mutate the worktree, engage the watcher, and collide with InkVault's unsaved/conflict model.

### 4.2 Closing preview

If the user closes the popup/read-only mode without pressing restore:

- discard `HistoricalPreview`;
- show the existing live `Document` again;
- do not touch the filesystem;
- do not alter undo history;
- do not alter Git state.

This makes “look at history” completely reversible.

## 5. “Play” / restore-to-commit without committing

The requested play action should restore the **file contents in InkVault**, but intentionally leave them as an uncommitted working-tree change.

Do this through the normal document model, not a Git worktree command:

1. ensure the historical blob is loaded successfully;
2. exit read-only preview;
3. replace the live editor buffer with the historical source as one editor transaction;
4. mark the document edited/dirty;
5. let the existing autosave/save worker write it atomically;
6. refresh file Git status after durable save;
7. show the Commit button because the restored content now differs from `HEAD` (unless the chosen commit is already `HEAD` for that file).

Benefits:

- existing conflict detection stays authoritative;
- external watcher behavior remains normal;
- undo can later be made to restore the pre-play contents naturally;
- “restore” does not secretly create a commit;
- no `git reset`, `checkout`, or `restore` can affect unrelated paths.

Before implementing, add a dedicated `EditorAdapter::replace_all_as_transaction`-style primitive if needed so the restore is one undo unit rather than a series of edits.

## 6. Worker architecture

### 6.1 Recommended modules

Keep Git process details out of `ui/window.rs`.

Suggested shape:

```text
crates/core/src/git/
  mod.rs          domain types + public service contract
  command.rs      safe process invocation and environment
  parse.rs        porcelain/log parsers
  worker.rs       bounded request/result channels + serialized mutating operations

crates/app/src/models/git_state.rs
  GitUiState      per-vault repository state, active-file status, history popup/preview state
```

If maintainers prefer external-tool ownership to remain app-level, `command.rs/worker.rs` may initially live under `crates/app/src/git/`; the important boundary is that GPUI rendering does not invoke `Command` directly.

### 6.2 Request model

Minimal requests:

```text
ProbeRepo { generation }
InitRepo { generation }
StatusFile { generation, document_id, path, document_revision }
CommitFile { generation, document_id, path, expected_revision, message }
HistoryFile { generation, document_id, path, limit }
ReadHistoricalFile { generation, document_id, path, commit_oid, historical_path }
```

Results carry the same identity/generation metadata. Mutating requests (`InitRepo`, `CommitFile`) are serialized. Read-only requests may eventually run in a small pool, but a single worker is sufficient for the first implementation and avoids process storms while users navigate rapidly.

Use bounded channels. On rapid navigation, coalesce/drop obsolete status requests instead of queueing hundreds of Git processes.

### 6.3 Process contract

Every process launch should:

- call Git directly (`Command::new("git")`), never a shell;
- use `git -C <vault-root>`;
- include `--` before user-derived pathspecs;
- set `GIT_LITERAL_PATHSPECS=1` so vault-relative paths are never interpreted as glob/pathspec magic;
- prefer NUL-delimited machine formats;
- set `GIT_TERMINAL_PROMPT=0`;
- set `LC_ALL=C` for parseable diagnostics where suitable;
- capture stdout/stderr separately;
- impose a bounded execution time / cancellation policy;
- return exit status + structured parsed output, not UI strings;
- redact nothing from note contents because commands should never put note content in command-line arguments.

For read-only status probes, `--no-optional-locks` reduces unnecessary optional repository locks.

## 7. Integration with current InkVault state flow

The current code already provides useful patterns:

- `WorkspaceWindow` owns long-lived UI state and receives background results.
- save operations are off-thread and returned through a result channel.
- vault scan/watcher and indexing use bounded/event-driven background paths.
- tab navigation already has stable flow identities and generation-sensitive deferred behavior.
- document save state already distinguishes dirty, clean, conflict, and missing conditions.

Git should compose with those mechanisms rather than create a parallel document lifecycle.

Suggested high-level state in `WorkspaceWindow`:

```text
GitUiState {
    repo_state,
    request_generation,
    active_file_status,
    history_popup,
    historical_preview,
    operation_in_flight,
}
```

On navigation, render immediately from the existing document and schedule `StatusFile`. Never show a modal spinner for normal status checks.

On watcher changes or successful save of the active document, debounce/reissue `StatusFile` instead of probing on every keystroke. The desired “does current hash differ from Git?” question is really Git status versus `HEAD`; computing an ad-hoc hash in the UI would duplicate Git's index/filter rules and should be avoided.

## 8. UI state rules

Header states:

- repo unavailable/not initialized: no history/commit buttons in header; initialization callout belongs in sidebar footer;
- repo ready + file clean: history button only;
- repo ready + file modified/untracked: history + blue Commit;
- status unknown/in-flight: retain last known state with a subdued busy indicator or temporarily disable Commit;
- repository operation error: history may remain if read path works; Commit disabled and error surfaced;
- historical preview: history remains active, Commit disabled, editor read-only, explicit “Back to current” afforded.

The commit button must not flicker on every keypress. Base it on the last durable Git status and refresh after the existing save debounce/explicit save. An optional tiny “unsaved” dot can remain driven by current save state.

## 9. Failure and edge cases

Must be handled before calling the feature complete:

- Git binary missing or not executable.
- Vault path contains spaces, Unicode, leading dash, newline, or other unusual characters.
- File is untracked.
- File was deleted/renamed externally.
- Repository has no commits yet (`HEAD` unborn).
- Detached HEAD.
- Merge/rebase/cherry-pick in progress.
- Index lock / another Git client running.
- Missing author identity.
- Git hooks fail or take a long time.
- File is ignored.
- File path was renamed historically.
- Submodules/worktrees (first version may mark unsupported explicitly).
- Parent repository vs vault-root repository ambiguity.
- User edits while a status/history request is running.
- User navigates to another file/vault before a result returns.
- Save conflict arises while a commit is waiting.

Do not bypass hooks by default. A hook failure is a commit failure and should be shown to the user. Because Git configuration and hooks are repository-controlled behavior, only enable mutating Git actions for vaults the user has explicitly opened/approved; do not silently run commit operations in an arbitrary repository discovered outside the vault root.

## 10. Tests required for implementation

### Pure parser tests

- porcelain v2 ordinary modified/staged/untracked records;
- `-z` paths with spaces and non-ASCII characters;
- history framing + `%cI` timestamps + `--numstat`;
- malformed/partial process output returns an error, never panics.

### Worker tests

- stale generation result is ignored;
- navigation coalesces obsolete status work;
- mutation requests are serialized;
- process timeout/cancellation leaves UI usable.

### Temporary-repository integration tests

Use `git init` in a temp directory when Git is available and mark these tests skipped/not-run with a clear reason when it is not.

Scenarios:

1. init empty vault;
2. commit tracked note;
3. modify note and detect changed state;
4. unrelated file staged + active file commit — unrelated stage must not enter the active-file commit;
5. untracked note policy;
6. UTF-8 filename;
7. history returns dates and line counts;
8. historical blob preview does not mutate worktree;
9. play/restore mutates only editor/worktree and creates no commit;
10. close preview restores the untouched live buffer;
11. rename history behavior;
12. Git hook failure propagates cleanly.

## 10.1 Iteration 6 command spike

The design was checked against the system Git available in the implementation sandbox (`git version 2.47.3`) using a temporary repository; no project files were involved. The spike verified four behaviors that the later integration should lock down with automated tests:

1. A tracked active note committed with `git commit --only ... -- <path>` entered the new commit while an unrelated already-staged file did **not** enter that commit and remained staged afterward.
2. Direct `commit --only` against an untracked note failed, while `git add --intent-to-add -- <path>` followed by the same path-limited commit succeeded. This gives the first implementation a narrow untracked-file path without staging unrelated content.
3. A tracked-file `commit --only` aborted by a failing pre-commit hook left the active tracked path unstaged while preserving the unrelated staged file; the future untracked path still needs explicit cleanup of its temporary intent-to-add entry on failure.
4. With `GIT_LITERAL_PATHSPECS=1`, `status --porcelain=v2 -z -- <path>` treated a filename containing pathspec metacharacters literally and emitted the path NUL-delimited.

This spike is evidence for the command contract, not a substitute for the implementation-time test matrix across the project's supported Git/macOS versions.

## 11. Implementation phases

### Phase A — read-only repository/status foundation

- service/worker boundary;
- repo probe;
- init callout + explicit init action;
- async active-file status;
- history icon + popup metadata;
- no commit/restore yet.

### Phase B — safe file commit

- durable-save gate;
- tracked-file one-click commit;
- untracked-file policy after integration tests;
- post-commit refresh;
- error states.

### Phase C — read-only history preview

- historical blob loading;
- ephemeral `HistoricalPreview`;
- read-only command routing;
- close-without-side-effects.

### Phase D — restore as dirty editor transaction

- replace-all editor transaction;
- restore from historical preview;
- autosave + Git status refresh;
- no implicit commit.

This order gives useful Git visibility first and keeps mutating behavior behind tested save/index contracts.

## 12. Why not `git2` first

A library is attractive for avoiding process startup and for richer object access, but it would add a dependency and a second set of Git behavioral/version details at a point where the requested feature is narrow. The app already has background-worker patterns, and status/history operations on single files are not latency-critical enough to justify expanding the dependency surface immediately.

Reconsider `git2` or another implementation only if profiling shows process launch is materially affecting navigation after coalescing/debouncing, or if later features require intensive graph/object operations. Keep the domain API independent so that switch is possible.

## 13. Primary references checked for this research

- Git `init`: https://git-scm.com/docs/git-init
- Git `status` porcelain formats: https://git-scm.com/docs/git-status
- Git `commit`, including `--only` / pathspec semantics: https://git-scm.com/docs/git-commit
- Git `log`, including `--follow`, pretty formats and numstat: https://git-scm.com/docs/git-log
- Git `show` and `<tree-ish>:<path>` examples: https://git-scm.com/docs/git-show
- Git global `-C`, `--no-optional-locks`, pathspec behavior: https://git-scm.com/docs/git
- Git `add` pathspec/NUL behavior if the untracked-file path is implemented: https://git-scm.com/docs/git-add

These references were re-checked on 2026-09-04 rather than relying on remembered Git behavior.
