# InkVault — Iteration 77 report

**Status:** **SUCCESS** on the reported bug, with one **finding** that changes what the repository
believes about its own audit. The two-line flat list's text previews now appear on the first frame the
list is painted, whatever put it there. The fix is one predicate and two call sites, and it adds no
read, no cache invalidation and no per-frame work — the two constraints the reader attached to the
request are both honoured. Along the way the source audit was found to have been **aborting** for three
iterations, hiding **17** failing guards; the abort is fixed and 4 of the 17 are repaired here, with the
remaining 14 reported as debt rather than quietly re-pinned.

**Task:** the reader reported that after restarting the app with the flat file list open — in
particular in the two-line mode, whose second line is a text preview — **every second line is empty**,
and that switching to another sidebar mode (the file tree) and back makes the previews appear. The fix
was to be made in a small iteration, explicitly **without** adding heavy unnecessary computation where
it is not needed, and **without** bringing back autoeffects such as all previews flickering whenever a
file changes in the editor.

**Baseline:** clean tree, HEAD = `2c0ac11` (iteration 76). Baseline gates: `cargo check --workspace`
0 errors, clippy clean, `fmt --all --check` clean, `cargo test --workspace` **912 passed / 0 failed**,
source audit `PASS=705 FAIL=1` **exit 127 — aborting**, which this iteration shows was not a baseline.

**Design record:** **ADR-0098** (the preview read asks the surface the sidebar paints; the audit harness
cannot be closed early by an apostrophe). It supersedes two implicit rules, both quoted: that a pump may
answer "which list is on screen" from the runtime panel field, and the recorded claim that the audit's
abort is not fixable by script.

---

## 1. The bug, and why it was not where it looked

### 1.1 The state is permanent, which rules out the cache

The preview cache is written by exactly one function, `request_flat_previews`, and that function runs on
the **pump** (`tick`, every `EVENT_PUMP` = 32 ms). A cold cache therefore self-heals within one pump —
the second lines would blink once and then be correct. The reported state does not heal, so the fault is
in the **gate**, not in the cache, the read, or the row.

### 1.2 Two questions about the same list, answered from two different fields

The renderer does not ask the runtime panel:

```rust
let surface = shell.resolved_surface(self.shell_surface());   // render_sidebar
```

ADR-0094 gave `resolved_surface` this rule: a **locked** file surface ignores the runtime panel and
returns the profile's own default. `Code` and `Notes` both pin `SidebarSurface::FlatFiles`. The
repository already asserts the disagreement, in `crates/core/src/shell/tests.rs`:

```rust
let code = shell_for(ShellProfile::Code);
// Locked: the file surface is the profile's, whatever the runtime panel was.
assert_eq!(code.resolved_surface(SidebarSurface::FilesTree), SidebarSurface::FlatFiles);
```

The constructor is where it is born: an ordinary vault starts at
`sidebar_panel_mode: SidebarPanelMode::Tree`, and the flat list is painted only because the *profile*
pinned it. Meanwhile the gate read the runtime field:

```rust
if !self.effective_flat_two_line()
    || !matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)
{
    return;
}
```

So the renderer painted the flat list while the gate rejected every read, for the whole session. Pressing
the flat-files control writes the runtime field, the gate passes, and the previews appear — the round
trip in the report. Under a locked profile that press need not change one painted pixel: the gate is the
only thing in the program that reads the field.

### 1.3 The same gate, one function away, did a second thing wrong

`reveal_pending_flat_file` carried the identical gate, and it is called from `render_flat_files` — i.e.
only when the flat list *is* the painted surface. The gate could therefore never be false for the right
reason and was wrong exactly when the profile pinned the surface: under `Notes`, a `Cmd+N` create armed
`pending_sidebar_reveal` (the arming condition accepts `Tree | FlatFiles`) and the reveal was dropped
and left **armed**, to fire on some later, unrelated mode switch. Same root cause, so it is fixed in the
same place rather than left as a second copy of the wrong question.

---

## 2. The fix

One predicate, in the file that owns "which surface is painted"
(`crates/app/src/ui/window/shell_policy.rs`):

```rust
pub(super) fn sidebar_paints_flat_files(&self) -> bool {
    self.shell().resolved_surface(self.shell_surface()) == SidebarSurface::FlatFiles
}
```

and both gates ask it. `self.shell()` is the *same* `Copy` value the last frame painted from —
`refresh_effective_shell()` is the first statement of `render`, and the constructor seeds the field with
a real `resolve(...)` — so the answer cannot disagree with the pixels for longer than a frame, and for
the startup case it is already right on the very first pump.

The rejected alternative is to **sync** `sidebar_panel_mode` to the resolved surface at startup. It is
rejected because the runtime panel is the reader's own state: ADR-0094 resolves at paint time precisely
so that leaving a profile gives the reader back the surface they had, and overwriting it would make
`Code` and `Notes` destructive to a choice they do not own.

### 2.1 The reader's two constraints, checked rather than asserted

| Constraint | How it is honoured |
|---|---|
| no heavy unnecessary computation | The predicate is one `match` on an already-computed `Copy` struct — no allocation, no I/O, no per-row work. Because it is **more** accurate than the field it replaces, it rejects *earlier* in strictly more states (a temporary surface open, the sidebar hidden), so the pump does **less** work than before in those states. No read was added anywhere. |
| no autoeffects (no "all previews flicker on any editor change") | The request path, the cache key and the stamp validation are untouched. The iteration-73 division of labour stands: the **row** reads a cached preview regardless of its mtime stamp (so a save never blanks a line), and the **pump** re-reads only the file whose node stamp differs from the cached entry's — an edit re-reads the edited file and nothing else. No path clears the cache wholesale. |

### 2.2 Files changed

| File | Change |
|---|---|
| `crates/app/src/ui/window/shell_policy.rs` | + `sidebar_paints_flat_files()` — the one answer to "which list is painted". |
| `crates/app/src/ui/window/mod.rs` | `request_flat_previews` and `reveal_pending_flat_file` gate on it (2 lines of code, 7 lines of comment). |
| `scripts/source-audit.sh` | The apostrophe fix; the iteration-30 guard re-pinned; the three iteration-67 guards re-pinned; two new iteration-77 guards; the bundling guard. |
| `scripts/audit-quote-check.py` | New: fails when a literal apostrophe closes a guard body early. |
| `docs/adr/0098-…md`, `docs/adr/README.md`, `CHANGELOG.md`, this report, `docs/working/inkvault-iteration-77-worklog.md` | The record. |

---

## 3. The finding: the audit has been aborting since iteration 74

This was not part of the brief. It was found while establishing the baseline, and it changes what the
last three iterations' evidence is worth.

### 3.1 Measured

```
$ bash ./scripts/source-audit.sh
… PASS=705 …
./scripts/source-audit.sh: line 2813: assert: command not found
EXIT=127
```

### 3.2 The cause is one apostrophe

Script line 2812 is prose **inside** a Python heredoc that is itself inside a single-quoted
`bash -c '…'` body:

```
2812: # through. It used to live in the popup's own answer handler, which no longer exists.
2815: PY50E'
```

`popup's` closes the outer single-quoted string. Bash ends the `check` command on that line, and the
next physical line becomes a shell command:

```
2813: assert "self.editor_is_read_only()" in guard, "a locked editor must refuse a spelling rewrite"
```

`assert` is not a program; it returns 127, and `set -euo pipefail` terminates the audit. **Everything
below line 2813 has never run** — 142 guards — in any iteration since 74.

### 3.3 Proof, on a copy

Measured on a copy of the script in `/tmp` with only `popup's` → `popups` (the repository file was not
touched for this measurement):

```
EXIT=1
SUMMARY: PASS=847 FAIL=17 TOTAL=91000ms
```

The recorded `FAIL=1` was an artifact of the abort. The harness had been hiding **17** failing guards.

### 3.4 What that means for iterations 74–76

All 17 are the class the repository already documents — a guard pinned to render-assembly source text
that a later iteration moved. That is exactly why the truncation went unnoticed: iterations 74, 75 and
76 each reported "identical `PASS=705 FAIL=1` before and after", and each was comparing a **truncated**
run against itself. The audit never reached the guards those iterations changed. The claim was true and
worthless at the same time, and the fix is the corollary now recorded in the project memory: *check that
the audit prints its own `SUMMARY` line before trusting its tally.*

### 3.5 What this iteration did about it, and what it did not

| | |
|---|---|
| Fixed | the apostrophe (`popup's` → "the answer handler of the caret popup"), and a new checker (`scripts/audit-quote-check.py`) run by a guard, which fails if a guard body ever grows a stray apostrophe again. Without it a guard added by this iteration would have been dead code. |
| Re-pinned | the 3 iteration-67 guards, because they cover exactly the code this iteration changes; and iteration 30's speech-projection guard, which was green on the regex `normalized.ch = .` — a strictly weaker pattern than the one its message names, because the quote characters had been spelled as bare apostrophes that closed the shell string. |
| **Left red, reported** | the remaining **14** stale pins from iterations 52–66. Re-pinning a guard is a change to an invariant, each needs its own mutation probe, and doing 14 unrelated ones inside a preview-bug iteration is the "verify by reading the diff" failure the repository warns about. They are listed in §5.2. |

---

## 4. Verification

### 4.1 The guards

* `Iteration 77 the preview read asks the surface the sidebar paints, not the runtime panel` — pins the
  predicate, pins the whole gate condition at both call sites, and pins the exact defect expression
  (`matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)`) **out** of both function bodies. The
  `not in` half is what makes the guard non-vacuous against the real regression: a substring pin on the
  predicate alone would survive its restoration whenever the predicate is still named in a doc comment.
* `Iteration 77 the audit harness cannot be closed early by an apostrophe` — runs the checker.
* `Iteration 77 decision record, worklog and report are bundled`.
* Re-pinned: the 3 iteration-67 guards and iteration 30's projection guard.

Probe results (`dist/run-probe-77.sh`, `dist/cases.iteration-77.json` — both under the gitignored
`dist/`, exactly where the iteration-67 case list lives; the durable artifact is the guard text itself
in `scripts/source-audit.sh`):

```
PROBE SUMMARY: non-vacuous=9 total=9 failures=0
```

and the same guards **unmutated** (`dist/check-guards-77.sh`), which is what rules out "failed for the
wrong reason":

```
unmutated: 6/6 pass
```

Each mutation removes the asserted text rather than extending it (a `Foo` → `Foo | Bar` mutation is
vacuous by construction), and the two audit-script cases *add* an apostrophe inside a guard body on
purpose — that is the defect the checker exists to catch.

### 4.2 The gates

| Gate | Result |
|---|---|
| `cargo check --workspace --locked` | **0 errors** |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **clean** (exit 0) |
| `cargo fmt --all --check` | **clean** (exit 0) |
| `cargo test --workspace --locked` | **912 passed / 0 failed** (exit 0) |
| `bash ./scripts/source-audit.sh` | **PASS=853 FAIL=14**, exit 1 — completes for the first time since iteration 74 |
| `cargo deny` | **not run** — not installed in this environment |

`cargo test` is **unchanged at 912**: the fix is a gate, the `resolved_surface` rule it relies on was
already covered by `the_resolved_surface_separates_the_file_lock_from_temporary_panels`, and no
automated harness drives a `WorkspaceWindow` (see §5.3).

The audit comparison the repository asks for (stash the change, run again, compare `PASS`/`FAIL`) is now
meaningful for the first time in three iterations, because the run reaches its own `SUMMARY` line. The
14 remaining failures are the same 14 the unmodified tree reports, and are listed in §5.2.

All three new iteration-77 guards and all six iteration-67 guards report `PASS` in the final run.

---

## 5. Debt and open items

### 5.1 A latent cost, deliberately not fixed

`request_sidebar_reveal_for_active_file` and `toggle_sidebar_follow_active` both ask
`sidebar_panel_mode == Tree` before calling `expand_tree_ancestors_for_file`. Under a profile that pins
the file surface the tree is never painted, so that work is wasted (it marks the session dirty for an
expansion nobody sees). It is a **cost, not a correctness bug**, it is not part of this report, and
fixing it belongs with the same "painted surface" audit this iteration started.

### 5.2 The 14 stale guards, newly visible

Each fails because a later iteration moved the source text it was pinned to. None of them indicates a
regression in the product; each needs a decision (re-pin, or re-express the invariant) and its own
mutation probe.

| # | Guard | The assertion that fails |
|---|---|---|
| 1 | the read-only lock refuses every editor change and shows the lock in the chrome | `ValueError: substring not found` — the guard's own `body()` helper can no longer find the function it slices |
| 2 | Iteration 52 right pane is resizable, host-shaped and outline-first | `let sidebar =` — the render assembly moved to `shell.sidebar_visible` in iteration 74 |
| 3 | Iteration 54 a wrapped match is one outline per visual row | each row starts at the layout left edge |
| 4 | Iteration 55 the spelling block is resolved before the menu is sized | (bare assertion) |
| 5 | Iteration 55 the sidebar name filter is a real field over the names on screen | the two file views, and no other sidebar surface |
| 6 | Iteration 55 a find hit is centred on its own row and only scrolls when it is off screen | (bare assertion) |
| 7 | Iteration 58 one filter builder serves both list surfaces with distinct ids and slots | (bare assertion) |
| 8 | Iteration 59 a manual scroll of the file list ends the follow | the body of `disable_sidebar_follow_for_manual_scroll` |
| 9 | Iteration 59 following centres the list and the reader position survives it | follow owns the scroll, so there is no reader position to record while it is on |
| 10 | Iteration 63 an editor drag names a source-line position and its round trip is the identity | the target must name the in-block offset in the stable space the forward direction divides by |
| 11 | Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the accent padlock | a double click on a tab must toggle its lock |
| 12 | Iteration 64 a tab carries a persisted colour label and its ground is a wash of it | an inactive tab takes a fifth of the label |
| 13 | Iteration 66 a tab context menu reveals its file in the file manager | the menu grew by one row |
| 14 | Iteration 66 a Git operation announces itself through the notice channel | `show_notice("Committing Git changes…")` |

### 5.3 Not verified by execution

The reported scenario was not reproduced by running the GUI. The mechanism is established from the
source and from the repository's own test of `resolved_surface` (§1.2), and the guard proves the gate
now asks the painted-surface question; but no automated test drives a `WorkspaceWindow` into a pinned
profile and asserts that a preview read was requested, so the end-to-end claim rests on that reasoning
rather than on a run.
