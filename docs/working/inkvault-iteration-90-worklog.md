# InkVault — iteration 90 working notes

**Date:** 2026-10-21
**Baseline:** `63943ca` (iteration 89 committed), clean worktree at the start.
**Host this session runs on:** macOS 15.6 / arm64 (`uname -a`), **not** Windows. Every Windows
claim below is therefore a source-level finding with the exact command/path that produced it; the
Windows-only runtime checks this iteration cannot perform are listed in §5 and in the report.

This file is the iteration's memory. It is updated after each step, not at the end.

---

## 0. What the assignment contains — seven items, nothing else

The two reports the reader pasted first (the Windows `fxc.exe` build failure and the Windows
spell-checker integration) are **iteration 89's scope and are already done** in `63943ca`:
`scripts/windows_fxc.sh`, `scripts/package_windows.sh`, the Justfile export, the persistent
PowerShell host in `platform/windows.rs`, and ADRs 0141–0144. They are **not** part of iteration 90
and are not re-opened here.

Iteration 90 is the reader's seven-item block. Three of the seven (4, 5, 6-of-89, i.e. the caret
reveal, the hidden bold markers and the window drag) are re-reports of items iteration 89 attempted;
this iteration re-checks the code 89 left and finishes the halves it missed. The seven:

1. **No console window may flash at startup on Windows.** Reported: an empty terminal window
   appears for a second at launch, followed by the Git callout.
2. **Git repository detection must not claim the vault is inside the user's home repository.**
   Reported: almost every vault says "inside another Git repository (`C:\Users\User`)" and
   one-click Git is disabled.
3. **Autocorrect: undo and the radius of a correction.**
   a. `Cmd+Z` sometimes needs two presses (macOS).
   b. A dismissed word can still be replaced after Enter — even two line breaks later.
4. **A caret that leaves the viewport is revealed at once**, not five Enter presses later
   (iteration 89 item 6; re-checked).
5. **Hidden trailing markers (`**Proxy**`) are shown when the caret touches them**, so the end of
   the line is editable (iteration 89 item 5; the reveal rule itself was not fixed there).
6. **The Windows header shows the note's name**, not only a clipped "modified" fragment, and the
   text fragment in the header can move the window.
7. **Creating a note while a tab is locked must not jump the locked note to its start.**

---

## 1. Evidence gathered before changing anything

### 1.1 The startup console window is a Git call without `CREATE_NO_WINDOW`

`crates/app/src/platform/mod.rs` has `hide_console_window` (`CREATE_NO_WINDOW`), and
`git/command.rs::git_command` uses it. Two Git launches bypass it:

```
$ grep -rn 'Command::new("git")' crates/app/src
crates/app/src/git/command.rs:16   (git_command — calls hide_console_window at :24)
crates/app/src/git/command.rs:96   (probe_repo's `git --version` — no flag)
crates/app/src/git/command.rs:610  (git_lfs_available — no flag)
```

`probe_repo` runs at workspace construction (`mod.rs:2899`, `GitRequest::ProbeRepo`), so its
`git --version` is the **first process the app spawns**. A GUI-subsystem process spawning a
console child without `CREATE_NO_WINDOW` gets a console allocated and painted for the child's
lifetime — the reader's empty terminal. The second (`git lfs version`) fires on a media commit.

### 1.2 Git is asked to `chdir` into a Windows verbatim path

`VaultRoot::open` canonicalizes (`crates/core/src/paths.rs:35`), and on Windows
`Path::canonicalize` returns a **verbatim** root-local-device path, `\\?\C:\Users\User\…`.
`git_command` passes exactly that to `git -C` (`git/command.rs:17`). Git for Windows cannot use
verbatim paths as its working directory or config location (measured in the wild: "unknown error
occurred while reading the configuration files"; `dunce`/`git_domain::path` exist for this exact
reason). Git's own repository discovery then runs with the **process** working directory, which for
a GUI app launched from Explorer or a Start-menu shortcut is `C:\Users\User` — the reader's
reported "wrong repository root" is the launcher's cwd, and the state is `InheritedRepository`
whenever that cwd happens to be inside any Git worktree.

Both halves are fixed at the source rather than special-cased in the probe:

* one `git_program()` constructor owns the console flag and the environment;
* every Git call is anchored with `current_dir(root)` on a path Git accepts (the verbatim prefix
  stripped), so repository discovery can never inherit the launcher's cwd;
* path comparison in `probe_repo` strips the same prefix on both sides before comparing.

The reader also reported the wrong root as the **user's home**. A repository whose worktree is the
home directory is a container for everything the reader owns (a dotfiles repo, or a stray
`git init`), not the vault's project; treating it as the vault's repository would disable version
history for every vault on the machine. That is a product rule, not a path bug, and it is stated in
ADR-0145 with tests.

### 1.3 The autocorrect radius is four bytes, and a line break is one of them

`crates/app/src/spelling/popup_state.rs:33` — `BOUNDARY_SLACK_BYTES = 4`, and
`closed_word_range` accepts any caret at most four bytes past a flagged word **as long as the bytes
in between are separators**. Two newlines are two bytes. That is exactly the reader's report: after
`word\n\n` the plan for `word` is still derivable, and on a later boundary keystroke it lands.
`dismiss_boundary` also only scans back over non-whitespace, so a word dismissed *after* a space
(`word |`) cannot be suppressed when the next boundary arrives.

The fix is a boundary-run rule instead of a byte count: one boundary insertion (one newline, one
separator character, or Tab's four spaces) closes a word; anything longer means the reader moved
on. The rule is one pure function, used by both the plan derivation and the dismissal.

### 1.4 The undo veto is one condition away from being unconditional

`edit_history` (`mod.rs:14344`) undoes first and then asks `veto_taken_back_correction`; the veto
only suppresses when the undo actually took the correction back. That is correct for "the undo
undid a later keystroke", but it leaves the **in-flight pass** as the other authority: the
suppression is the only thing that stops ADR-0092's deferred apply from landing the same
correction again, and it is inserted only on the exact undo that removed the correction. The
macOS-only "sometimes needs twice" could not be reproduced on this host (§5), so what this
iteration does is make the suppression **recorded for every veto, including a departed one**, and
add the missing pure-state test that the deferred apply cannot re-land a vetoed word. The
unreproduced runtime path is reported honestly rather than claimed fixed.

### 1.5 The Windows header clips the name because it is the only shrinkable item

`render_document_breadcrumbs` (`mod.rs:19742`): the trail's items are
`[path…][name][(modified)]`; the name and the path parts are `min_w(0)` with default shrink, the
modified label is `flex_none`. On Windows the row also carries the caption cluster (~138 px) and
the two drag pads, so the flex line is over-subscribed and every shrinkable item is compressed —
**the name squeezes to zero first**, while the modified label keeps its width. That is the report:
name invisible, only a clipped "modified" fragment left. The header's text is also not a drag
region, which is why the visible fragment cannot move the window.

The fix gives priority in this order: **name (never shrinks) → path (shrinks first) → modified
(shrinks last, clipped)**, and makes the non-interactive text of the header part of the native
drag area (the file name keeps its double-click).

### 1.6 The locked-tab jump is a follow-up action, not navigation

`AppEvent::ItemCreated` (`mod.rs:3913`) calls `navigate_to_file(CurrentTab)`, which refuses inside
a locked tab with a notice — and then unconditionally calls `focus_editor_body_start()` because
`open_note` is true. That call moves the caret/scroll of the **locked note** to its first line: the
reader's "перескок на начало файла". Creation and its follow-up are the same block today. The fix
returns a `NavigationOutcome` from `navigate_to_file`, and the follow-up runs only for the tab the
note actually landed in — opening the new note in a new tab when the current one is locked.

### 1.7 The late caret reveal is a countdown, and a countdown is not patience

The report: after a few Enter presses the caret is below the viewport, and the view keeps not
following — the reader counted about **five more line breaks** before the view came back.

Iteration 89 tried to fix this by raising a frame budget: `CARET_REVEAL_PRECISE_FRAMES` went
four → eight, and its own comment says the budget *"used to expire before the row had ever been laid
out — the 'sometimes the caret stays off screen' half of the report"*. Raising the number is the
tell that the shape is wrong. The deferred reveal (`mod.rs:21124` in the baseline) was:

```
if self.editor.pending_caret_reveal_precise > 0 {
    if self.ensure_active_caret_visible_after_edit() { cancel } else { …decrement… }
}
```

and `reveal_active_caret` answered a **bool that meant "the shaped pass ran"**, not "the caret is
visible". Every frame that could not answer — the shaped layout still describing the previous
revision, the painted-row capture still at the previous scroll offset — spent one frame and looked
identical to a finished reveal. Eight frames at 60 Hz is 133 ms; when they were gone the request was
**cancelled**, so the viewport was corrected only when a later keystroke re-armed it. Each keystroke
re-arms, spends eight frames, gives up: the correction therefore arrives several keystrokes after
the caret left the screen, which is the reported symptom. `EDITOR_LIST_OVERDRAW_PX` (96 px ≈ five
rows) is the other half of the picture: the row the caret sits in is painted before it is visible,
so a pass that trusts painted rows believes it has answered when it has not.

The fix is a **target with a deadline** instead of a countdown: `pending_caret_reveal_until` is an
`Instant` (`CARET_REVEAL_BUDGET = 750 ms`), `reveal_active_caret` answers `CaretReveal::
{Settled, Moved, Unresolved}` honestly (an unanswered frame is `Unresolved`, never "done"), and
`caret_reveal_keeps_running` keeps the request alive until the caret is settled or the deadline
passes. A cut row that the coarse pass declines no longer ends the reveal either — it is the shaped
pass's turn, and the request survives long enough for it to arrive.

### 1.8 What iteration 89 left in place (re-checked by source, not by report)

| item | code |
|---|---|
| caret reveal margin and idempotence | `CARET_REVEAL_MARGIN_ROWS` (`mod.rs:427`), `unpainted_row_reveal_delta` (`editor_scroll.rs`) |
| hidden trailing markers | `pointer_edge_beyond_glyphs` (`editor_pointer.rs`) — but the **reveal** rule (`RevealMode::reveals`) still excludes a caret exactly at a marker's end |
| drag regions | `drag_pad`/`drag_fill` (`caption.rs`) and `no_drag_region_wraps_a_child` (`tests.rs:2270`) |

Item 5's remaining half is concrete: `RevealMode::reveals(start..end)` uses `cursor < end`, so a
caret at `source.end` of `**Proxy**` (the position item 5 of iteration 89 made reachable) does not
reveal the closing stars. The marker is reachable but invisible — exactly the report.

---

## 2. Code map

| concern | file |
|---|---|
| console flag, one Git constructor | `crates/app/src/platform/mod.rs`, `crates/app/src/git/command.rs` |
| verbatim-path conversion for external tools | `crates/app/src/platform/paths.rs` |
| repository classification | `crates/app/src/git/command.rs` (`probe_repo`, new `classify_repository`) |
| autocorrect radius / dismissal | `crates/app/src/spelling/popup_state.rs` |
| autocorrect undo veto | `crates/app/src/ui/window/mod.rs::edit_history`, `spelling.rs` |
| hidden-marker reveal | `crates/core/src/display_map/builder.rs` (`RevealMode::reveals`) |
| deferred caret reveal | `models/editor_view_state.rs` (`pending_caret_reveal_until`), `ui/window/editor_scroll.rs` (`CaretReveal`, `caret_reveal_keeps_running`) |
| breadcrumb layout, drag text | `crates/app/src/ui/window/mod.rs`, `caption.rs` |
| create-note follow-up | `crates/app/src/ui/window/mod.rs` (`ItemCreated`, `navigate_to_file`) |
| tests | `crates/app/src/git/command.rs`, `platform/windows.rs`, `spelling/popup_state.rs`, `ui/window/tests.rs`, `crates/core/tests/display_map_golden.rs` |

## 3. Plan and status

| # | step | status |
|---|---|---|
| 1 | Worklog with evidence | **done** |
| 2 | One Git constructor: console flag + anchored cwd + verbatim-safe path; probe classification + home rule | **done** |
| 3 | Autocorrect boundary rule + dismissal behind a separator + tests | **done** |
| 4 | Deferred caret reveal is a target with a deadline, not a frame countdown | **done** |
| 5 | Hidden markers revealed when the caret touches their end | **done** |
| 6 | Breadcrumb priority (name never shrinks) + header text drag regions | **done** |
| 7 | `ItemCreated` follows a `NavigationOutcome`; locked tab opens the note in a new tab | **done** |
| 8 | Gates: fmt, clippy, tests, audit; ADRs, CHANGELOG, report | **done** |

## 4. Verification log

| command | result |
|---|---|
| `cargo test -p inkvault-app --bin inkvault --no-run` (baseline) | builds |
| `cargo check -p inkvault-app --bin inkvault --tests` (after every edit) | clean |
| `cargo fmt --all` then `cargo fmt --all -- --check` | clean |
| `cargo clippy -p inkvault-app -p inkvault-core --all-targets` | exit 0; the only warning is the pre-existing `block`/`proc-macro-error2` future-incompat note from dependencies |
| `cargo test --workspace` | **1087 passed, 0 failed** |
| `bash scripts/source-audit.sh` | `SUMMARY: PASS=944 FAIL=0` (944 guards, 13 s, 4 jobs) |
| `python3 -S scripts/audit-quote-check.py scripts/source-audit.sh` | `OK: no apostrophe closes a guard body early` |

### 4.1 The nine new guards were checked against the baseline

A guard that passes on both sides of the change is a description, not a guard. Each of the new
iteration-90 assertions was run against a worktree at `63943ca` before the audit was allowed to
pass, and every one of them fails there:

| guard key | at `63943ca` |
|---|---|
| `Command::new("git")` occurrences / `git_program()` | 3 / absent |
| `RevealMode::reveals` accepts a caret at `end` | no |
| `closing_tail_is_one_boundary` | absent |
| `pending_caret_reveal_until` (deadline) | absent |
| `enum NavigationOutcome` | absent |
| `drag_text` in the header | absent |

### 4.2 One harness defect found while writing them

The first audit run aborted with `line 1792: assert: command not found` under `set -e`. Cause: the
comment I had just added to the titlebar guard contained a bare apostrophe (`header's`) inside a
`bash -c '…'` body, which closed the single-quoted string one line early. `audit-quote-check.py` is
exactly the checker for this failure mode (iteration 77's); it was not wrong, it simply had not run
yet when the abort happened. The apostrophe was removed, the checker passes, and the failure is kept
in this note because the next person to add prose to a guard body will meet it too.

## 5. What this host cannot verify

These are stated here and in the report, and are **not** claimed as fixed:

1. **The console window at launch (item 1).** `CREATE_NO_WINDOW` is applied by
   `platform::hide_console_window` and the test counts `Command::new("git")`, but this session runs
   on macOS, where no console is allocated. The reader's launch is the acceptance test.
2. **The repository probe against a real home-level repository (item 2).** `classify_repository` is
   a pure function with three tests; the probe's behaviour with an actual `git init` at the home
   directory on Windows was not run here.
3. **The header's rendered width and its `WM_NCHITTEST` (item 6).** The layout priority and the
   `drag_text` builder are pinned by source guards; the measured widths and hit codes are Windows.
4. **`Cmd+Z` needing two presses (item 3a).** The state rule (`forget_plan_overlapping`) is tested;
   the macOS spelling pipeline against a live window was not reproduced, so the runtime path is
   reported as *addressed by rule*, not *reproduced and closed*.
5. **The reveal as pixels (item 4).** The suite has no GPUI window harness, so the evidence is
   `caret_reveal_keeps_running`, `CaretReveal::from_delta` and the existing delta idempotence tests —
   the decision, not a rendered scroll.
6. **`cargo deny` was not run**, as in iteration 89.
