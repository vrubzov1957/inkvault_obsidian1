# Iteration 92 worklog — Git without Git, `Cmd+Z` again, the resize frame, and a way to see the window

**Baseline:** `62beb1d` (iteration 91) plus one uncommitted change in
`crates/app/src/ui/window/caption.rs` (`drag_text` takes `impl Into<Hsla>`) that predates this
iteration and is **not** mine; it is left untouched.
**Host:** Windows, `x86_64-pc-windows-msvc`, pinned toolchain 1.98.0 (installed).
**Scope:** the reader's four items, the toolchain resolver, and the reader's follow-up that the
missing-Git notice belongs in the sidebar rather than over the note.

---

## 1. The task, numbered, with a verifiable done-criterion

| # | Item | Done when |
|---|---|---|
| 1 | Git must not be a hidden requirement | When no `git` is runnable (PATH stripped, or a GUI launch whose PATH omits it), the app starts, every Git surface says *why* and *what to install*, and the file sidebar carries a `Download Git` / `Hide` callout. No panic, no spawned console, no repeated launch attempts. A `git` that exists outside the GUI PATH (Homebrew, `%ProgramFiles%\Git`) is found anyway. |
| 2 | `Cmd+Z` needs a second press when it reaches an autocorrection | With a correction accepted, another word typed and undone, **one** `Cmd+Z` at the correction reverts it and it stays reverted; the state after that press has no record that can land it again. A regression test drives the state machine in that order and fails on the old route. |
| 3 | Width changes: reflow latency and scrollbar/minimap blink | A resize (sidebar toggle, fullscreen, window drag) re-wraps the text in the same frame the editor's width changes, and the editor scrollbar / minimap band never disappears for a frame when it was visible before the resize. Both are measured, not asserted by eye. |
| 4 | A compact debug harness | `--debug-bridge PORT` accepts JSON-line commands: type text, press a key chord, click, resize, read a state snapshot, take a screenshot. Driven by one small script in `tools/`. Nothing is compiled into a release build that a reader runs. |
| 5 | The toolchain resolver serves every recipe | `just test`, `clippy`, `fmt`, `build-*`, `spelling-*`, plugin recipes and `package-*` all run `cargo`/`rustc` through `scripts/cargo_toolchain.sh`, so a WSL shell and Git Bash behave the same. A guard test pins that no recipe calls a bare `cargo`. |

## 2. Code map

| Area | Files | What changed |
|---|---|---|
| Git launch | `crates/app/src/git/command.rs` | one cached resolver for the executable; `git_program` chooses the resolved path; `probe_repo` reports `GitRepoState::Missing` |
| Git missing state | `crates/app/src/git/mod.rs`, `git/worker.rs` | `GitBinary::Missing { searched }` and `GitRepoState::Missing` are ordinary states, not errors |
| Git sidebar notice | `crates/app/src/ui/window/git.rs`, `ui/window/mod.rs` | file-surface callout with guidance, `Download Git`, session-scoped `Hide`; the editor-column alert removed |
| Spelling undo | `ui/window/spelling.rs`, `spelling/popup_state.rs`, `models/spelling_state.rs` | a request retires `applied` into `departed` through `remember_departed` |
| Resize | `ui/window/mod.rs` (editor render, reconciliation canvas, scrollbar metrics, minimap dispatch) | paint-time width mismatch requests one follow-up frame; width changes keep the minimap band |
| Harness | new `crates/app/src/debug_bridge.rs`, `ui/window/debug.rs`, `main.rs` flag, `tools/ux-probe/` | closed command channel, state snapshot, standard-library driver |
| Toolchain | `Justfile`, `scripts/cargo_toolchain.sh` | every recipe through the resolver |
| Search test | `crates/search-index/tests/term_frequency.rs` | release the old reader before deleting its database, so the test is valid on Windows |

## 3. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| 1a | The app requires a system Git and the only fallback is an error | `git_program()` was `Command::new("git")`; `probe_repo` mapped a launch failure to `Unavailable` | Confirmed (code), replaced by the resolver |
| 1b | A GUI launch cannot see a Git that is installed | macOS LaunchServices PATH is `/usr/bin:/bin:/usr/sbin:/sbin`; no candidate list existed in the code | Confirmed (code); candidates added |
| 1c | The app crashes or spams when Git is missing | run the built app with the resolver forced to miss and inspect the runtime state | Missing state reached; no crash; temporary bypass removed |
| 2 | a route other than the veto lands the reverted correction | drive a correction, the next word, and `Cmd+Z`; snapshot `applied`/`departed`/`suppressed` | reproduced, then fixed; regression test passes |
| 3 | the width the editor shapes at is the *previous* frame's list bounds | read `viewport_width` against the painted bounds and the wrap columns on each frame | confirmed: rows shaped at the old width for 184–555 ms |
| 4 | a real input path can be driven without a release surface | send text and keys through the window handlers; check `state` and a screenshot | confirmed on Windows; release install refuses |
| 5 | recipes call `cargo` directly | `grep -n '^    cargo' Justfile` | confirmed: 12 recipes used a bare `cargo`; all now resolve |

## 4. Plan and progress

- [x] Reconnaissance, worklog
- [x] Item 5 — toolchain resolver in every recipe
- [x] Item 1 — Git resolution, missing state, and the sidebar notice (the reader redirected the original startup-alert design)
- [x] Item 4 — debug bridge + driver
- [x] Item 3 — measured, then fixed
- [x] Item 2 — reproduced, then fixed
- [x] Gates: fmt, check, clippy, tests, audit
- [x] ADRs, CHANGELOG, report

## 5. Findings

### 5.1 Git without Git

- The old launch was the bare program name plus an `Unavailable` result when the spawn failed. A
  reader without Git saw the consequence — a broken history surface — but not the requirement.
- `git_binary()` now asks `INKVAULT_GIT`, then bare `git`, then the platform install locations and
  adopts the first candidate whose `--version` begins `git version`. The answer is cached for the
  process. `probe_git_version` is the only probe and it hides the console.
- Missing is represented as `GitBinary::Missing { searched }` and `GitRepoState::Missing`, so the
  rest of the app can reason about it without pattern-matching an error string.
- The notice was moved from the editor column into the file sidebar after the reader reported the
  top alert clipped its own actions. It now has the same ground, border and text style as the other
  repository callouts, says which operations need Git, offers `Download Git`, and has `Hide` for the
  session. The guidance says install, then restart, because the executable answer is cached.
- Verification: with a stripped `PATH`, the resolver still found
  `C:\Program Files\Git\cmd\git.exe`, proving platform-install discovery. Reaching the *missing*
  state on this host required a temporary local resolver bypass, because Windows restores
  `ProgramFiles` for every child process; the state reported `Missing`, `missing_notice: true`,
  `binary: null`, `searched: ["git"]`. The reader visually confirmed the sidebar banner looks right.
  The bypass is removed and the production resolver is restored. Screenshot capture through
  `PrintWindow` was unreliable on this host, so the visual confirmation is the reader's, not a
  saved image.

### 5.2 One `Cmd+Z` reverts the correction

- `begin_request` replaced the visible/pending proposal for the next word but left `applied` in
  place. The next boundary keystroke retired it, but the undo route could reach the correction
  before the departed memory was seeded, so the first press reverted the text and the pass in flight
  landed it again.
- `begin_request` now calls `retire_applied`, which moves `applied` into `departed` through the same
  `remember_departed` helper the caret-leaving path uses. The helper de-duplicates by range and
  corrected text, pushes newest-first and truncates at 32.
- Regression test: `opening_a_request_for_the_next_word_keeps_the_previous_correction_vetoable`
  drives correction → next word → undo and asserts the record is vetoable and suppressed.
- Spellchecker check: the test vault reported dictionary `Ready`, `pass_revision` advanced and
  `pass_ranges` populated (1–2 ranges, depending on the sample). The reader then visually confirmed
  highlighting and replacement work. No spelling regression was found; the only change in this area
  is the undo bookkeeping. The replacement probe was not used as a gate because the reader had
  already confirmed the behaviour and asked to finish.

### 5.3 Reflow, scrollbar and minimap

- The editor's rows were shaped from the previous list width; the new width was adopted on the
  following paint, and a widening container did not overflow, so no unrelated frame was guaranteed.
  Measured stale wrapping was 555 ms on widening, 184 ms on narrowing and about 230 ms on a sidebar
  toggle.
- A reconciliation canvas in `EditorSurface::render` compares the shaped width with the painted
  bounds and requests exactly one follow-up frame on a mismatch. The list's measured-row width is
  compared too, so the scrollbar extent re-measures in the same breath.
- The scrollbar suppresses the “content fits” answer on the frame that just re-measured: a zero
  maximum offset there means “not measured yet”, not “fits”. Before this guard the thumb vanished
  for a frame.
- The minimap snapshot is cleared only on a document change. A column change keeps the old band on
  screen and dispatches the rebuild immediately; the 400 ms debounce remains for typing. The old
  clearing rule was ADR-0081; ADR-0167 supersedes that clause.
- Probe result: after the fix the wrap columns and painted width agreed at the first observable
  sample (about 92 ms round trip), and the minimap row count stayed at 243 across sidebar toggles
  and resizes; no `None` row-count frame was observed. The scrollbar stayed present.

### 5.4 The debug harness

- `--debug-bridge PORT` (or `--debug-bridge=PORT`) starts a loopback JSON-line socket. Commands are
  `state`, `type`, `key`, `resize`, `click`, `quit`; unknown commands and fields are rejected.
- Text goes through the platform input handler and keys through the window's real keystroke
  dispatch, so the harness measures the production input path. Click is sent as a real Win32 pointer
  event because GPUI 0.2.2's synthetic mouse API is private.
- `install` refuses to install in a release build. `tools/ux-probe/ux_probe.py` is the client:
  standard library only, with `state`, `type`, `key`, `resize`, `click`, `shot`, `watch`, `script`
  and `quit`. Its screenshot path uses Win32 GDI and says so on other hosts.
- The state snapshot exposes the last painted frame width, editor viewport and wrap width,
  scrollbar visibility/extent, minimap row count, Git state and spelling records.

### 5.5 Toolchain and tests

- The resolver that only `dev`/`build-release` used now serves every Just recipe. The `clean`
  recipe was rewritten around it, so a guard that looked for the literal `cargo clean` was updated
  to the resolved spelling; the behaviour is unchanged.
- The search-index test `term_frequency_reader_reopens_after_index_rebuild` failed on Windows only
  because it deleted a database while its reader still held the file. It now drops the reader first,
  which is what the app does when it receives `IndexChanged`; the answer is 1 document, not the old
  and new index combined.

## 6. Check log

| Command | Result |
|---|---|
| `cargo fmt --all --check` | pass |
| `cargo check --workspace --all-targets --locked` | pass |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | pass |
| `cargo test --workspace --locked` | pass; 678 app tests among the workspace suites |
| `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=953 FAIL=0` |
| `cargo deny check` | not run: `cargo-deny` is not installed on this host (`error: no such command: deny`) |
| `python tools/ux-probe/ux_probe.py …` | `state`, key, resize and screenshot probes exercised on Windows |
| `git status --short` / `git diff --check` | final worktree inspection; nothing committed |
