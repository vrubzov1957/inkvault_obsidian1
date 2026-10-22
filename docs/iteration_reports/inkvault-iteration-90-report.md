# Iteration 90 report — Git stops guessing, the caret follows the reader, and the header shows the note

**Date:** 2026-10-21
**Baseline:** `63943ca` (iteration 89 committed), clean worktree at the start.
- Status: PARTIAL — all seven reader items are addressed and pinned by unit tests or source guards;
the Windows runtime checks that need the reader's host (the console flash, the repository probe
against a real home-level repository, the header's drag hit test) were **not** measured from this
macOS session, and the "`Cmd+Z` needs two presses" path could not be reproduced here. Both limitations
are stated in §8 rather than papered over.
**Scope:** the reader's seven-item block only. The two reports pasted alongside it (the Windows
`fxc.exe` build failure and the Windows spell checker) are **iteration 89's scope and are already
delivered** in `63943ca` — `scripts/windows_fxc.sh`, `scripts/package_windows.sh`, the Justfile
export, the resident PowerShell host and ADRs 0141–0144. They are not re-opened here.

---

## Headline

| # | item | before | after |
|---|---|---|---|
| 1 | empty terminal window at launch on Windows | `probe_repo`'s `git --version` — the first process the app spawns — had no `CREATE_NO_WINDOW` | one `git_program()` constructor owns the flag and the environment; a test counts `Command::new("git")` and allows exactly one |
| 2 | every vault "inside a Git repository" at `C:\Users\…` | a verbatim `\\?\C:\…` root passed to `git -C` (Git cannot `chdir` it, so discovery fell back to the launcher's cwd), and any ancestor counted as inherited | every call anchored by `current_dir` + the plain spelling; `classify_repository` treats a home-level repository as a container |
| 3a | `Cmd+Z` sometimes needs two presses | the undo reverted the correction but left the plan that named the restored text | an undo that overlaps a plan's window forgets it |
| 3b | a rejected word replaced after `Enter` (even two breaks later) | four-byte radius; a newline is one byte, so `word\n\n` was inside it | a line break ends the word's radius as a whole run; a dismissed word behind a space is found again |
| 4 | caret leaves the viewport, view follows several line breaks later | an eight-frame countdown that was *cancelled* on expiry, where an unanswered frame looked like a finished reveal | a target with a 750 ms deadline, a three-way answer, and a cut row handed to the shaped pass |
| 5 | no caret after `**Proxy**` at the end of a line | the reveal rule excluded a caret exactly at a hidden run's end | both edges of a run reveal it, and the projection key agrees |
| 6 | Windows header shows no name, only a clipped "modified"; the fragment does not drag | the name was the first shrinkable item in an over-subscribed row; header text was not a drag region | identity never shrinks, the path gives way, and `drag_text` makes the visible fragment move the window |
| 7 | creating a note in a locked tab jumps the locked note to line 1 | `navigate_to_file` returned `()`, so the refused navigation still ran the "caret in the new note" follow-up | navigation returns `NavigationOutcome`; a refusal opens the note in a new tab and the follow-up waits for `created_note_is_on_screen` |

---

## 1. Items 1 and 2 — starting Git without a console, and asking it about the right directory

Both are the same structural mistake seen from two sides: **the app trusted each call site to be
complete**. The console flag lived in one constructor and three launches bypassed it; the repository
path was a verbatim `\\?\C:\…` that Git for Windows cannot use, and nothing anchored discovery, so
Git answered about the launcher's working directory — `C:\Users\User` — which is exactly the path the
reader saw in the callout.

The fixes are at the sources rather than at the symptoms (ADR-0145, ADR-0146):

- `git_program()` is the only place `Command::new("git")` appears. It applies
  `hide_console_window` (which is `CREATE_NO_WINDOW` on Windows), the prompt/locale/pathspec
  environment, and it is what the startup probe and the LFS probe now ask for.
- `platform::paths::external_tool_path` converts `\\?\C:\…` → `C:\…` and `\\?\UNC\…` → `\\…`, and
  refuses to guess for anything else. `git_command` passes `current_dir(root)` (which accepts a
  verbatim path) **and** `-C <plain>`: the two always name the same directory.
- `probe_repo` compares both sides through `comparable_path`, and `classify_repository` decides
  `Ready` / `NotRepository` (home container) / `InheritedRepository` / `Error` as a pure function.

The home rule is a product decision, not a path fix: a repository whose worktree is the reader's home
folder contains every vault on the machine, so inheriting it would disable one-click Git everywhere
and let a commit touch files outside the vault. The vault answers `NotRepository` and may initialize
its own repository.

---

## 2. Item 3 — the radius of a correction, and the undo that did not stick

**3b (radius).** `BOUNDARY_SLACK_BYTES = 4` was measured against same-line typing, but a newline is
*one* byte: `word\n\n` was inside the budget, so a rejected word two paragraphs up was still "the
word the boundary just closed". `closing_tail_is_one_boundary` is now the rule and it is a whole-run
rule — a single `\n` or `\r\n` is the boundary; anything containing a line break plus more is the
reader moving on; a tail without one keeps the four-byte same-line budget, so `, ` and Tab's indent
unit behave as ADR-0092 measured them. The dismissal half had a second defect: `dismiss_boundary`
scanned back over non-whitespace, so `Escape` after a space recorded nothing and the next `Enter`
found the word correctable again. It now requires a separator at the boundary and trims whitespace
before scanning back. ADR-0147.

**3a (undo).** The plan the pass derived has a **textual** guard. After an undo restored the
original text, the guard passed again and the next boundary keystroke re-landed the correction the
reader had just taken back — a second route to the same word that the suppression set could not
close, because the plan had already been derived. `forget_plan_overlapping` clears a plan whose
window the undo touched, from the veto path where the applied range is known. ADR-0148.

The reader tied 3a to macOS ("через раз"), so it is reported as a state rule that is pinned by
`an_undo_forgets_a_plan_that_names_the_text_it_restored`, not as a runtime bug reproduced here (see
§8).

---

## 3. Item 4 — the reveal was an eight-frame countdown

The report has two halves: a paste leaves the caret out of view, and with `Enter` the view corrects
several line breaks *after* the caret crossed the edge.

The deferred reveal existed because the block an edit creates has no layout on the frame the edit
lands. Its lifetime was a countdown (`CARET_REVEAL_PRECISE_FRAMES = 8`, raised from four in
iteration 89 — its own comment records that the budget expired before the row was laid out, which is
the tell that the unit was wrong), and `reveal_active_caret` answered a `bool` that meant *"the
shaped pass ran"*. So:

- a frame where the shaped layout still described the previous revision and the painted-row capture
  was at the previous scroll offset looked **exactly like a finished reveal** and spent one of the
  eight;
- when the eight were gone the request was **cancelled**, so the viewport was corrected only when a
  later keystroke re-armed it — several keystrokes after the caret left the screen;
- `EDITOR_LIST_OVERDRAW_PX` is 96 px (about five rows), so the caret's row is painted well before it
  is visible and a pass that trusts painted rows can believe it has answered.

ADR-0149 replaces the countdown with a target: `pending_caret_reveal_until` is an `Instant` (750 ms),
`reveal_active_caret` answers `CaretReveal::{Settled, Moved, Unresolved}` honestly, and
`caret_reveal_keeps_running` keeps the request alive until the caret is settled or the deadline
passes. A cut row — the one case the coarse pass must decline — is now `Unresolved` instead of
"done", which is what lets the shaped pass finish the job on the frame its layout arrives. The coarse
painted-row pass also gained the two-row margin the unpainted pass got in iteration 89, so a row
revealed to the very edge does not need the next keystroke to scroll again.

---

## 4. Item 5 — a caret at the end of a hidden run

Iteration 89 made the position past `**Proxy**` reachable (ADR-0140, ADR-0144) but the reveal rule
still used `cursor < end`, and a line that ends with a hidden run has no character after it — so the
only positions that could reach the stars were the one inside the run and the one at its end, and the
end was excluded. `RevealMode::reveals` and `inline_reveal_spans_at` now both accept `<= end`, so the
projection that decides which spans to reveal and the key that decides when to rebuild it cannot
disagree. ADR-0150; pinned by `a_caret_at_the_end_of_a_hidden_run_reveals_it`, which also asserts
that a `**bold** tail` still stops revealing at the separating space.

---

## 5. Item 6 — the name is identity, and header text is part of the handle

The breadcrumb trail is `[path…][name][(modified)]`. The name and the path parts were `min_w(0)` with
default shrink, the modified label was `flex_none`, and the trail itself was `flex_none`. On Windows
the row also carries the caption cluster (~138 px) and two drag pads, so the line was
over-subscribed: every shrinkable item gave way, **the name squeezed to zero first**, and the label
that survived was the one the reader described as "a clipped fragment".

ADR-0151 sets the priority explicitly — name `flex_none`, path parts shrink first, modified label
last to be clipped — and makes the trail `flex_initial` so it is the child that gives way instead of
the row being clipped at both ends. `caption.rs` gains `drag_text`: a drag region whose only child is
a label. ADR-0142 forbids a drag region around a **control** because `WM_NCHITTEST` answers from the
parent first, so a button underneath would stop responding; text has no hitbox, which is why a title
bar's own text is part of its handle everywhere. `no_drag_region_wraps_a_child` now names this as the
single exception, pins it to exactly one child, and counts the text-bearing builders so a second one
cannot appear quietly.

---

## 6. Item 7 — creating a note is not the same act as arriving in it

`AppEvent::ItemCreated` created the file, asked the current tab to navigate, and then ran the
"put the caret in the body" follow-up **unconditionally**. A locked tab refuses the navigation — by
design, and it says so — so the follow-up operated on the tab that still showed the old note and
moved *that* note's caret and scroll to its first line.

ADR-0152 makes navigation answer `NavigationOutcome::{Opened, AlreadyShown, RefusedLocked,
Unsupported}` instead of `()`. The create gesture then: on `RefusedLocked`, opens the note in a **new
tab** (the lock is a statement about *that* tab); and runs the follow-up only when
`created_note_is_on_screen(outcome, active_file, file_id)` — the answer says the file is on screen
**and** the model agrees. Pinned by `a_created_notes_follow_up_waits_for_it_to_be_on_screen`.

---

## 7. Gates

| command | result |
|---|---|
| `cargo fmt --all -- --check` | clean |
| `cargo clippy -p inkvault-app -p inkvault-core --all-targets` | no warnings from the workspace (only the pre-existing `block`/`proc-macro-error2` future-incompat note) |
| `cargo test --workspace` | **1087 passed, 0 failed** |
| `bash scripts/source-audit.sh` | `SUMMARY: PASS=944 FAIL=0` (9 new iteration-90 guards) |
| `python3 -S scripts/audit-quote-check.py scripts/source-audit.sh` | `OK` — no apostrophe closes a guard body early |

The audit gained a section for this iteration (Git program and repository classification, the
correction radius, the undo plan, the reveal lifetime, the reveal edges, the header priority, the
navigation answer, and the bundle itself). The bundle guard also checks that ADRs 0141–0144 are in
`docs/adr/README.md`: iteration 89 shipped those four records but never indexed them, and an
unindexed record is a decision nobody can find.

Each new assertion was also run against a worktree at the baseline commit before the audit was
allowed to pass: `Command::new("git")` is 3 and `git_program()` is absent there, `reveals` does not
accept a caret at `end`, `closing_tail_is_one_boundary`, `pending_caret_reveal_until`,
`enum NavigationOutcome` and `drag_text` are all absent — the guards fail on `63943ca` and pass on
this tree, which is what makes them guards rather than descriptions.

---

## 8. Limitations, stated as limitations

- **This session ran on macOS** (`darwin`, arm64). Item 1's console flash, item 2's probe against a
  real home-level repository, item 6's `WM_NCHITTEST` behaviour and the header's rendered width are
  Windows facts. What is verified here is the code path and the rule: one constructor with
  `CREATE_NO_WINDOW`, `current_dir` + plain `-C`, a home-container classification, a name that is
  `flex_none` inside a shrinkable trail, and `drag_text` in the breadcrumb. The runtime observations
  in the reader's report are the acceptance test this iteration cannot run.
- **Item 3a's runtime path was not reproduced.** The macOS `Cmd+Z` "twice" symptom needs the
  platform spelling pipeline against a live window; what landed is the state rule that closes the
  second route to a vetoed correction, with a test on the plan/undo interaction.
- **Item 4's pixel behaviour was verified as a decision, not as a rendered scroll.** The suite has no
  GPUI window harness, so the evidence is `caret_reveal_keeps_running` (an unanswered frame past the
  old eight-frame budget still runs), the three-way answer, and the existing idempotence tests for
  both reveal deltas.
- **`cargo deny` was not run** (as in iteration 89: it is not part of the local gate chain here).
