# InkVault — iteration 77 worklog

One report, one question: **why are every two-line flat list's previews empty on the first frame
after a restart, and only correct after a round trip through another sidebar mode?**

Repo state at start: clean tree, HEAD = `2c0ac11` (iteration 76, ADR-0097).

The reader's report, verbatim:

> Баг — когда после перезапуска приложения открывается экран плоского списка (в частности
> двустрочный режим (вторая строка — превью текста) — то все вторые строки пустые. Нужно перейти в
> иной режим сайдбара (например на дерево файлов) и когда возвращаемся в режим плоского списка — то
> появляется верно превью.

And the two constraints on the fix, also verbatim:

> не переутяжеляя ни тяжелыми лишним вычислениями там где не надо, не возвращая автоэффекты (типа
> мерцания превьюшек всех при любом изменении файла в редакторе).

---

## 1. Task list, each with a checkable done-criterion

| # | Task | Done-criterion |
|---|---|---|
| 1 | The preview reads must start on the first frame the flat list is painted, whatever put it there | the pump's gate asks the surface the sidebar **paints** (`EffectiveShell::resolved_surface(shell_surface())`), not the window's runtime panel; a guard pins the gate and a probe proves the runtime-mode form fails it |
| 2 | No heavy computation is added where it is not needed | the gate is one `match` on an already-computed `Copy` struct; when the flat list is *not* the painted surface the pump does strictly **less** work than before (the gate rejects earlier in more cases) |
| 3 | No autoeffect returns | the request path, the cache key and the stamp validation are untouched: a note edited in the editor still re-reads **that one file** and no other; nothing invalidates the cache wholesale |
| 4 | The audit harness stops aborting | `bash ./scripts/source-audit.sh` reaches its own `SUMMARY` line instead of dying at a leaked shell command |

---

## 2. Reconnaissance

### 2.1 The preview path, read end to end

The two-line flat list is iteration 67's work (ADR-0088). Three pieces, and the bug is between two
of them:

* **The renderer** (`render_flat_files`, `crates/app/src/ui/window/mod.rs:15571`) computes the rows,
  syncs `flat_list_ids` (`sync_flat_list_rows`), and each row reads its preview out of
  `flat_preview_cache` **during paint**. Iteration 73 deliberately made that read ignore the entry's
  mtime stamp — that was the fix for the *flicker* the reader reported earlier, and it must stay.
* **The reader** (`request_flat_previews`, `:14620`) runs on the pump (`tick`, `:2950`), takes the
  bounded window `flat_preview_window(logical_scroll_top().item_ix, row_count)`, reads the missing
  bodies in **one** `background_spawn`, stamps each entry with the node's `modified`, and notifies
  once. Nothing about this is wrong.
* **The gate** — `:14621`:

  ```rust
  if !self.effective_flat_two_line()
      || !matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)
  {
      return;
  }
  ```

### 2.2 The two questions that disagree

The renderer does not ask `sidebar_panel_mode` at all. It asks the **shell**:

```rust
let surface = shell.resolved_surface(self.shell_surface());   // render_sidebar, :16558
```

and iteration 74 gave `resolved_surface` this rule (ADR-0094, `crates/core/src/shell/resolver.rs:103`):
a **locked** file surface ignores the runtime panel and returns the profile's own default. `Code` and
`Notes` both pin `SidebarSurface::FlatFiles`.

The project already tests exactly this disagreement — `crates/core/src/shell/tests.rs:570`:

```rust
let code = shell_for(ShellProfile::Code);
// Locked: the file surface is the profile's, whatever the runtime panel was.
assert_eq!(code.resolved_surface(SidebarSurface::FilesTree), SidebarSurface::FlatFiles);
```

So the two answers are **guaranteed** to disagree in the reported situation, and the constructor
(`:2702`) is where the disagreement is born: an ordinary vault starts with
`sidebar_panel_mode: SidebarPanelMode::Tree` — the flat list is painted only because the *profile*
pinned it.

### 2.3 The mechanism, in order

1. Start with the `Notes` (or `Code`) profile active. The constructor sets
   `sidebar_panel_mode = Tree`, and `effective_shell.file_surface = { locked: true, default: FlatFiles }`.
2. Frame 1 paints `resolved_surface(Tree) = FlatFiles`: the flat list, in two-line mode
   (`Notes` locks `flat_two_line: true`). `render_flat_files` runs, so `flat_list_ids` is populated
   and every row paints its second line **empty**.
3. Every pump, `request_flat_previews` returns at the gate: the runtime panel is `Tree`. **No read is
   ever requested.** The cache stays empty for the life of the session, so the empty second lines
   are not a latency artifact — they are the permanent state.
4. The reader presses the flat-files control. `show_flat_files` (`:11789`) sets
   `sidebar_panel_mode = FlatFiles`. The gate now passes, the batch is read, the cache fills, and the
   previews appear. **The round trip is the fix**, which is precisely what the report describes.

Note the mode switch need not change a single painted pixel — under a locked profile both modes
paint the flat list. It is the *runtime* field that moved, and the gate is the only thing reading it.

### 2.4 What is *not* the cause

* **Not a cold cache on the first frame.** A cold cache self-heals in one pump (32 ms); this state
  never heals.
* **Not `flat_list_ids` being empty at startup.** It is populated by the first `render_flat_files`,
  and the pump retries every 32 ms afterwards.
* **Not the stamp filter.** That was removed from the *row* in iteration 73; the row already reads
  whatever the cache holds.
* **Not `effective_flat_two_line()`.** That reads the shell and is already `true` under `Notes`.

### 2.5 The same defect in the mirror: `reveal_pending_flat_file`

`:14576` carries the identical gate:

```rust
if !matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles) {
    return;
}
```

It is called from `render_flat_files` (`:15597`), i.e. **only** when the flat list is the painted
surface — so the gate can never be *false* for the right reason, and is *wrong* exactly when the
profile pinned the surface. Under `Notes`, a `Cmd+N` create arms `pending_sidebar_reveal`
(the arming condition at `:3641` accepts `Tree | FlatFiles`) and the reveal is then silently dropped
and left armed for a later, unrelated mode switch. Same root cause, so it is fixed here too — one
predicate, two call sites, instead of two copies of the wrong question.

Observed but **out of scope**, recorded so it is not lost: `:14418` and `:14536` also ask
`sidebar_panel_mode == Tree` before `expand_tree_ancestors_for_file`. Under a pinned profile the tree
is never painted, so that work is wasted (it marks the session dirty for an expansion nobody sees).
It is a cost, not a correctness bug, and it is not part of this report.

### 2.6 The measurement that must not be broken: no autoeffects

The reader's second constraint is about a *previous* mistake in this exact code. Iteration 73's note
in the row (`:15972`) records it: the row used to filter the cache entry on
`entry.modified == node.modified`, so an ordinary save blanked the preview for the one-to-few frames
until the re-read landed — "the preview blinked on every save".

The invariant that must survive this iteration, stated so a probe can check it:

* the **row** reads the cache **regardless of stamp** (a stale preview beats an empty line);
* the **pump** re-reads a row only when `node.modified` differs from the cached entry's stamp, so an
  edit re-reads the edited file **and nothing else**;
* no path clears `flat_preview_cache` wholesale.

This iteration touches the gate only. It adds no read, no invalidation, and no per-frame work.

---

## 3. The fix

One predicate, in the file that owns "which surface is painted", so the pump and the renderer cannot
disagree again (`crates/app/src/ui/window/shell_policy.rs`):

```rust
pub(super) fn sidebar_paints_flat_files(&self) -> bool {
    self.shell().resolved_surface(self.shell_surface()) == SidebarSurface::FlatFiles
}
```

and both call sites ask it. `self.shell()` is the *same* `Copy` value the last frame painted from —
`refresh_effective_shell()` is the first statement of `render` (`:23566`) and the constructor already
seeds it with a real `resolve(...)` (`:2625`), so the predicate is correct on the very first pump, not
one frame late.

Why this and not "sync `sidebar_panel_mode` to the resolved surface at startup": the runtime panel is
the reader's own state and the resolver deliberately does not mutate it (ADR-0094). Adopting the
profile's default into it would destroy where the reader was, so that exiting the profile could not
give it back. The renderer resolves at paint time for exactly this reason; the pump has to ask the
same question rather than the window has to change its state.

---

## 4. The audit harness aborts — root cause found and fixed

The repo's standing note says the audit is red since iteration 74 and **aborts** with
`line 2794: assert: command not found`, exit 127, `PASS=705 FAIL=1`, and that a scripted fix is "not
possible". That is worth re-measuring before inheriting it.

Measured this iteration (clean tree, before any change):

```
$ bash ./scripts/source-audit.sh
PASS=705  (and the last line is:)
./scripts/source-audit.sh: line 2813: assert: command not found
EXIT=127
```

**The cause is one apostrophe.** `scripts/source-audit.sh:2812` is a prose comment *inside* a Python
heredoc that is itself inside a single-quoted `bash -c '…'` body:

```
2812: # through. It used to live in the popup's own answer handler, which no longer exists.
2815: PY50E'
```

`popup's` closes the outer single-quoted string. Bash therefore ends the `check` command on that
line, and the next physical line becomes a **shell command**:

```
2813: assert "self.editor_is_read_only()" in guard, "a locked editor must refuse a spelling rewrite"
```

`assert` is not a command → 127 → `set -euo pipefail` terminates the script. Everything after line
2813 has never run, in any iteration since iteration 74 — including all 142 guards that follow.

Proof, measured, on a **copy** of the script in `/tmp` (the repo file was not touched for this
measurement), with only `popup's` → `popups`:

```
EXIT=1
SUMMARY: PASS=847 FAIL=17 TOTAL=91000ms
```

So the recorded "`FAIL=1`" was an artifact of the abort: the harness has been hiding **17** failing
guards. 3 of them are iteration 67's own guards for the flat list — the feature this iteration
touches — and the other 14 are stale pins from iterations 52–66. All 17 are of the documented class
("a guard pinned to render-assembly source text that a later iteration moved"), which is why the
recorded "no new failures" evidence from iterations 74–76 was vacuous: those iterations compared
`PASS=705 FAIL=1` against itself on a run that never reached the guards they changed.

Scope decision for this iteration, stated plainly: the apostrophe is fixed (it is a defect in the
harness, and without it a guard added by this iteration would be dead code), and the **3 iteration-67
guards** are re-pinned because they cover the code being changed. The **14 unrelated stale pins are
left red and reported** rather than silently re-pinned — they are a separate, pre-existing debt and
each one needs its own probe.

---

## 5. Verification

* `cargo check --workspace --locked` — 0 errors; `cargo clippy --workspace --all-targets --locked -- -D
  warnings` — clean; `cargo fmt --all --check` — clean.
* `cargo test --workspace --locked` — **912 passed / 0 failed**, unchanged from the iteration-76
  baseline. The fix is a gate; the `resolved_surface` rule it relies on was already covered by
  `the_resolved_surface_separates_the_file_lock_from_temporary_panels`, and no automated harness drives
  a `WorkspaceWindow`, so there is no new unit test to add and the end-to-end claim rests on that
  reasoning (report §5.3).
* `bash ./scripts/source-audit.sh` — **PASS=853 FAIL=14, exit 1**, and it reaches its own `SUMMARY`
  line for the first time since iteration 74. All 3 new iteration-77 guards and all 6 iteration-67
  guards report `PASS`.
* New guard `Iteration 77 the preview read asks the surface the sidebar paints, not the runtime panel`,
  pinned to the predicate and both call sites and proven able to fail by `guard_probe.py`
  (`dist/cases.iteration-77.json`, `dist/run-probe-77.sh`): **`non-vacuous=9 total=9 failures=0`**, with
  `dist/check-guards-77.sh` showing the same guards pass unmutated (**6/6**).
* Re-pinned iteration-67 guards, each re-proven by its own mutation case.
* `cargo deny` is not installed in this environment → **not run**.

---

## 6. Window maps regenerated (intermediate data, no refactor)

The iteration-70/71 maps had gone stale: the module gained `shell_policy.rs` and `spelling.rs` since,
`mod.rs` grew by 624 lines, and neither map carries the code that this iteration's own fix touched.
Both were regenerated with `tools/rust-file-map`, reproducing the iteration-71 invocation exactly
(the built binary directly, no flags, so the default `--max-rows 40` applies) so the two generations
are **diffable against each other**:

```sh
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/mod.rs \
  -o docs/working/inkvault-iteration-77-window-mod-rs-map.md
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/*.rs \
  -o docs/working/inkvault-iteration-77-window-module-map.md
```

Both record `Parsed from commit 808f8cf` / `Working tree clean`, and no file carries a `(dirty)`
marker. Headline numbers, and the delta against the iteration-71 map:

| | iteration-71 | iteration-77 | delta |
|---|---:|---:|---:|
| Files | 31 | 33 | +2 |
| Lines | 42 300 | 45 572 | +3 272 |
| Items | 1 467 | 1 615 | +148 |
| Functions | 1 019 | 1 111 | +92 |
| Tests | 87 | 95 | +8 |
| `mod.rs` lines | 23 275 | 23 899 | +624 |

`mod.rs` alone is 23 899 lines, **275 top-level items**, 542 functions and methods, and **82.6 % of it
is a single `impl WorkspaceWindow`** (19 746 lines, 494 items). That impl is the refactor target when
the split is picked up; the module map's per-file counts (functions and tests summed across all 33
files) are the invariant a move must preserve.

**No refactor was performed in this iteration** — the maps are reconnaissance, and this section exists
so the iteration that does the split knows which map supersedes which.
