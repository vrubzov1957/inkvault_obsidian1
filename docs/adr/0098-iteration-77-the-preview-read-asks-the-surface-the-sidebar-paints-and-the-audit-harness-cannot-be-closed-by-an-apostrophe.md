# ADR-0098 — Iteration 77: the preview read asks the surface the sidebar *paints*, and the audit harness cannot be closed early by an apostrophe

**Status:** accepted

**Supersedes:** two implicit rules, quoted.

1. The implicit rule that "which file list is on screen" is the window's runtime panel field, everywhere
   a **pump** asks the question:

   > `|| !matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)` — the gate of
   > `request_flat_previews`, and
   > `if !matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles) { return; }` — the gate of
   > `reveal_pending_flat_file`.

   What stands: a *renderer* may read the runtime panel as an input (it does, through
   `shell_surface()`) and the runtime panel stays the reader's own state, never overwritten by a
   profile. What is superseded is that a **non-renderer** may answer "what is painted" from it. The
   painted surface is `EffectiveShell::resolved_surface(shell_surface())` and only that; a pump that
   needs the answer asks it.

2. The implicit rule, recorded in the repository notes since iteration 74, that the audit's abort
   (`assert: command not found`, exit 127) is **not fixable by script**:

   > "A scripted fix is still not possible for the recorded reasons (the backend probe
   > (`git cat-file -e`) cannot accept a directory, 17 guards do arithmetic on `grep -c`, 3 use raw
   > `grep -A/-B`, some guards are **Python** (`FileNotFoundError: … window.rs`))."

   What stands: those are real reasons why the *bodies* of some guards cannot be mechanically
   rewritten. What is superseded is that they are the reason for the **abort**. They are not: the
   abort has one cause and it is a single character.

## Context

### 1. The report

> Баг — когда после перезапуска приложения открывается экран плоского списка (в частности
> двустрочный режим (вторая строка — превью текста) — то все вторые строки пустые. Нужно перейти в
> иной режим сайдбара (например на дерево файлов) и когда возвращаемся в режим плоского списка — то
> появляется верно превью.

The previews are not late, they are **never requested**. `request_flat_previews` is the only writer of
the preview cache and it is called from the pump (`tick`, every `EVENT_PUMP` = 32 ms), so a cold cache
self-heals within a pump. This state does not heal, which puts the fault in the gate, not in the cache.

### 2. Two questions, two answers, one list

`render_sidebar` paints the **resolved** surface:

```rust
let surface = shell.resolved_surface(self.shell_surface());
```

and ADR-0094 gave `resolved_surface` this rule: a **locked** file surface ignores the runtime panel and
returns the profile's own default. `Code` and `Notes` both pin `SidebarSurface::FlatFiles`. The project
already tests the disagreement (`crates/core/src/shell/tests.rs`):

```rust
let code = shell_for(ShellProfile::Code);
// Locked: the file surface is the profile's, whatever the runtime panel was.
assert_eq!(code.resolved_surface(SidebarSurface::FilesTree), SidebarSurface::FlatFiles);
```

The constructor is where the disagreement is born: an ordinary vault starts at
`sidebar_panel_mode: SidebarPanelMode::Tree`, and the flat list is painted only because the *profile*
pinned it. So for the whole session the renderer paints the flat list while the pump's gate reads
`Tree` and returns before requesting a single read. Pressing the flat-files control writes the runtime
field, the gate passes, and the previews appear — the round trip in the report. Under a locked profile
that press need not change one painted pixel; the gate is the only thing that reads the field.

### 3. The same gate in the mirror

`reveal_pending_flat_file` is called from `render_flat_files`, i.e. **only** when the flat list is the
painted surface. Its gate can therefore never be false for the right reason, and is wrong exactly when
the profile pinned the surface: under `Notes`, a `Cmd+N` create arms `pending_sidebar_reveal` (the
arming condition accepts `Tree | FlatFiles`) and the reveal is dropped and left armed for a later,
unrelated mode switch.

### 4. The constraint that must not be traded away

The reader's second clause — "не возвращая автоэффекты (типа мерцания превьюшек всех при любом
изменении файла в редакторе)" — refers to a defect iteration 73 already fixed and documented in the
row: the row used to filter the cache entry on `entry.modified == node.modified`, so an ordinary save
blanked the preview for the frames between the save and the re-read. The division of labour that
replaced it is the invariant:

* the **row** reads the cache regardless of stamp (a stale snippet beats an empty line);
* the **pump** re-reads a row only when the node's `modified` differs from the cached entry's stamp,
  so an edit re-reads the edited file and nothing else;
* no path clears `flat_preview_cache` wholesale.

### 5. The harness

Measured on a clean tree at `2c0ac11`:

```
$ bash ./scripts/source-audit.sh
… PASS=705 …
./scripts/source-audit.sh: line 2813: assert: command not found
EXIT=127
```

Line 2812 is prose **inside** a Python heredoc that is itself inside a single-quoted `bash -c '…'`
body:

```
2812: # through. It used to live in the popup's own answer handler, which no longer exists.
2815: PY50E'
```

`popup's` closes the outer single-quoted string. Bash ends the `check` command on that line, and the
next physical line becomes a shell command — `assert "self.editor_is_read_only()" in guard, …` — which
is not a program. It returns 127, and `set -euo pipefail` terminates the audit. Everything after line
2813 has never run, in any iteration since 74.

Proof, on a copy of the script in `/tmp` with only `popup's` → `popups`:

```
EXIT=1
SUMMARY: PASS=847 FAIL=17 TOTAL=91000ms
```

The recorded `FAIL=1` was an artifact of the abort: the harness had been hiding **17** failing guards,
3 of them iteration 67's own guards for the flat list this iteration touches, and 14 stale pins from
iterations 52–66. All 17 are the documented class — a guard pinned to render-assembly source text that
a later iteration moved — which is why iterations 74–76 could report "no new failures, identical
`PASS=705 FAIL=1`": they were comparing a truncated run against itself, and it never reached the
guards they changed.

## Decision

**1. One predicate answers "what is painted", and every non-renderer asks it.**
`WorkspaceWindow::sidebar_paints_flat_files` in `crates/app/src/ui/window/shell_policy.rs`:

```rust
pub(super) fn sidebar_paints_flat_files(&self) -> bool {
    self.shell().resolved_surface(self.shell_surface()) == SidebarSurface::FlatFiles
}
```

`request_flat_previews` and `reveal_pending_flat_file` both gate on it. `self.shell()` is the same
`Copy` value the last frame painted from — `refresh_effective_shell` is the first statement of `render`
and the constructor seeds it with a real `resolve(...)` — so the answer cannot disagree with the pixels
for longer than a frame, and for the startup case it is already right on the very first pump.

The rejected alternative is to **sync** `sidebar_panel_mode` to the resolved surface at startup. It is
rejected because the runtime panel is the reader's own state: ADR-0094 resolves at paint time precisely
so that leaving a profile can give the reader back the surface they had. Overwriting it would make
`Code` and `Notes` destructive to a choice they do not own.

**2. The gate is a gate, not a read.** No read, no cache invalidation and no per-frame work is added.
The predicate is one `match` on an already-computed `Copy` struct, and because it is *more* accurate
than the runtime field it rejects earlier in strictly more cases (a temporary surface is open, the
sidebar is hidden), so the pump does less work than before in those states.

**3. The apostrophe is fixed and a checker stops it returning.** `popup's` → "the answer handler of the
caret popup", plus `scripts/audit-quote-check.py`, run by a new guard, which fails when a literal
apostrophe appears inside a guard body other than as one of the two standard shell escapes
(`'"'"'` / `'\''`). Without it a guard added by this iteration would be dead code, and the next prose
apostrophe would hide the next 17 failures.

**4. The guards this iteration touches are re-pinned, and the rest are reported, not silenced.** Three
iteration-67 guards are re-pinned to the constructs that replaced their originals (the gate, the row's
stamp-free read, the helper that asks the composed shell), and iteration 30's projection guard is
re-pinned from a regex weaker than its own message to the whole two-branch construct. The 14 remaining
stale pins are left red and listed in the iteration report: re-pinning a guard is a change to an
invariant, each one needs its own probe, and doing them inside a preview-bug iteration would be exactly
the "verify by reading the diff" failure the repository already warns about.

## Consequences

* A profile that pins the file surface now reads its previews from the first frame the list is painted,
  which is the reported bug. The first read is still one pump behind the first paint (`flat_list_ids` is
  populated by the render), so the honest state is one frame of empty second lines — bounded and
  self-healing, unlike the permanent state it replaces.
* The pump no longer reads previews for a list that is not on screen (a temporary surface open, the
  sidebar hidden) — a small cost removed, not added.
* `reveal_pending_flat_file` no longer drops a queued reveal under a pinned profile, and no longer
  leaves one armed to fire on an unrelated mode switch.
* The audit reaches its own `SUMMARY` line for the first time since iteration 74, so `PASS`/`FAIL` is a
  measurement again and the "stash and compare" workflow runs against a complete result.
* The audit is still **red**: 17 failures are now visible where 1 was recorded. 3 are repaired here, 14
  are pre-existing stale pins from iterations 52–66 and are reported as debt rather than re-pinned.

## Verification

* `sidebar_paints_flat_files` is pinned by a guard together with both call sites, and the exact defect
  expression (`matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)`) is pinned **out** of
  both function bodies, so restoring it is caught even though the predicate is still named nearby.
* New guard `Iteration 77 the preview read asks the surface the sidebar paints, not the runtime panel`,
  plus `Iteration 77 the audit harness cannot be closed early by an apostrophe`, plus the bundling
  guard. Each proven able to fail by `guard_probe.py` with `dist/cases.iteration-77.json` —
  `non-vacuous=9 total=9 failures=0`, with `dist/check-guards-77.sh` showing the same guards pass
  unmutated (6/6), which is what rules out "failed for the wrong reason".
* The row's stamp-free read and the helper's composed-shell read are pinned by the re-pinned iteration
  67 guards, each with its own mutation case.
* `cargo deny` is not installed in this environment → **not run**.
