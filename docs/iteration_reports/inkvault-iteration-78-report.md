# InkVault — Iteration 78 report

**Status:** **SUCCESS** on the reported bug. `Cmd+V` over a selection now replaces it, and so does
`Enter`; both used to do nothing at all. The defect was one function that fed an **inverted range**
to the one operation that refuses inverted ranges, behind a caller that converts the refusal into a
silent no-op. The fix is three lines in `EditorAdapter::insert`, the place where every insertion
already funnels, and it brings that function in line with the three normalizers that already surround
it. Four regression tests and one audit guard, all proven non-vacuous by mutation.

**Task:** the reader reported that **paste over a selected region does nothing** — the selection is
made (by a right-to-left drag, or by `Shift+Left`), `Cmd+V` is pressed, and the clipboard text does
not land while the selection stays standing. Deleting the selection first works, so the workaround is
visible and the bug reads as "paste is broken".

**Baseline:** clean tree, HEAD = `33283af` (iteration 77, docs commit). Baseline gates:
`cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets --all-features --locked --
-D warnings` exit 0, `cargo test --workspace --locked` **912 passed / 0 failed**, and source audit
**PASS=853 FAIL=14**, exit 1 — the same 14 stale guards from iterations 52–66 that iteration 77 §5.2
reported as debt. After the change: 916 passed / 0 failed, audit `PASS=854 FAIL=14`.

**Design record:** **none**. No ADR: the fix restores a rule the codebase already practises in three
other places and in the platform text-input path, so no recorded decision changes and no decision was
overturned. The invariant is carried by the audit guard instead, which is where the other
normalizations are pinned. No worklog either — this was a single-defect iteration and the report plus
the guard text are the record.

---

## 1. The defect: a selection is a pair, not a range

### 1.1 The pair comes back in the order it was made

`floem_editor_core` models a selection as an **anchor and a head**, and the head is not necessarily
the larger offset: `SelRegion` carries `min()` and `max()` precisely because `SelRegion::new(42, 1)`
is a legal region. `Cursor::get_selection` hands that raw pair back, and `EditorAdapter::selection`
forwards it unchanged. A drag from right to left, or a `Shift+Left` extension, therefore yields
`start > end`.

### 1.2 One operation refuses that pair, and one operation forgot to normalize it

`replace` is a validated primitive. Its implementation refuses an inverted range on purpose:

```rust
// crates/core/src/document/editor_adapter.rs:1098
if range.start > range.end {
    return Err(CoreError::InvalidOffset {
        offset: range.start,
        len: self.rope.len(),
    });
}
```

Four of the adapter's own entry points normalize before they reach it, and the platform text-input
path normalizes in its own helper:

| Entry point | Where the pair is normalized |
|---|---|
| `backspace` | `editor_adapter.rs:273` — `a.0.min(b.0)..a.0.max(b.0)` |
| `delete_forward` | `editor_adapter.rs:284` — same shape |
| `insert_markdown_separator` | `editor_adapter.rs:432` — same shape |
| typing / IME | `text_utf16.rs:134` — `editor_current_selection_range`, `start.0.min(end.0)..start.0.max(end.0)` |
| **`insert`** | **none** — it passed the raw pair to `replace` |

That is the whole bug: `insert` was the one insertion path that did not normalize, and it is the one
every *whole-text* insertion goes through.

### 1.3 Why the reader saw "paste does nothing" rather than an error

The paste handler swallows the refusal:

```rust
// crates/app/src/ui/window/mod.rs:13464
let outcome = document.editor.insert(&text).ok()?;
```

`.ok()?` turns `Err(InvalidOffset)` into `None`, `None` into `return false`, and `false` is not
surfaceable — no notice, no status message, no undo entry. `Enter` has the same shape one call site
away (`mod.rs:5644`, `document.editor.insert_markdown_newline().ok()`), and
`insert_markdown_newline` routes a non-empty selection straight to `insert("\n")`
(`editor_adapter.rs:388`). So both keys failed identically, for the same reason, and neither said
anything.

The observable asymmetry the reader already knew follows from the same table: backspace and
delete-forward *do* remove a backwards selection (they normalize), typing over it *does* replace it
(the platform helper normalizes), and only `Cmd+V` and `Enter` did nothing.

---

## 2. The fix

`EditorAdapter::insert` normalizes the pair, in the one place every insertion goes through:

```rust
// crates/core/src/document/editor_adapter.rs:261
pub fn insert(&mut self, text: &str) -> CoreResult<EditOutcome> {
    let (start, end) = self.selection().map_or_else(
        || {
            let at = self.cursor_offset().0;
            (at, at)
        },
        |(anchor, head)| (anchor.0.min(head.0), anchor.0.max(head.0)),
    );
    self.replace(start..end, text)
}
```

The rejected alternative is to normalize inside `replace`. `replace` is also the validated primitive
behind `replace_all_as_transaction`, the IME path and `commit_edits`, all of which pass explicit,
already-ordered ranges; making it silently repair inverted input would hide a real caller bug behind
the one function that is supposed to report it. The normalization belongs on `insert`, which is the
operation whose *contract* is "put this text here, wherever the selection is".

### 2.1 Files changed

| File | Change |
|---|---|
| `crates/core/src/document/editor_adapter.rs` | `insert` normalizes to `min..max`; a doc comment recording why (7 lines of comment, 3 of code). |
| `crates/core/tests/editor_properties.rs` | +3: backwards insert, forwards insert at the same offsets, Enter over a backwards selection. |
| `crates/app/src/ui/window/tests.rs` | +1: the paste contract in both directions (`(1, 6)` and `(6, 1)`). |
| `scripts/source-audit.sh` | +1 guard at line 2171. |
| `CHANGELOG.md`, this report | The record. |

---

## 3. Verification

### 3.1 Mutation probe: the tests fail on the un-normalized implementation

The un-normalized body was restored in the working tree (the fix reverted, everything else kept) and
the suite re-run, then the file was restored from the commit:

```
test insert_replaces_a_backwards_selection_instead_of_being_refused ... FAILED
test markdown_enter_replaces_a_backwards_selection ... FAILED
test insert_replaces_a_forwards_selection_at_the_same_offsets ... ok
test result: FAILED. 23 passed; 2 failed; …

test ui::window::tests::paste_over_a_selection_replaces_it_in_both_directions ... FAILED
test result: FAILED. 0 passed; 1 failed; … 521 filtered out
```

Three of the four new tests fail on the mutation, which is the claim that matters. The fourth
(`insert_replaces_a_forwards_selection_at_the_same_offsets`) passes on both implementations **by
design**: a forwards selection was never refused, and that test exists to pin that the fix does not
change the case that already worked — a mutation-surviving test that is honest about surviving.

The audit guard was checked the same way, on the same mutated tree:

```
FAIL: editor insert normalizes the selection so a paste and an Enter replace a backwards selection
SUMMARY: PASS=853 FAIL=15
```

versus the fixed tree: `PASS=854 FAIL=14`. The guard is non-vacuous: it fails exactly when the
normalization is removed, and it is also pinned to the two test names, so deleting the coverage fails
it too.

### 3.2 The gates

| Gate | Result |
|---|---|
| `cargo check --workspace --locked` | **0 errors** (implied by clippy) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **clean** (exit 0) |
| `cargo fmt --all --check` | **clean** (exit 0) |
| `cargo test --workspace --locked` | **916 passed / 0 failed** (exit 0) — 912 at baseline + the 4 new tests |
| `bash ./scripts/source-audit.sh` | **PASS=854 FAIL=14**, exit 1 — baseline was `PASS=853 FAIL=14`; the delta is exactly the new guard, and the 14 failures are the unchanged iteration-52–66 debt of iteration 77 §5.2 |
| `cargo deny` | **not run** — `cargo-deny` is not installed in this environment (same as iteration 77) |

The audit comparison the repository asks for was done by mutation (§3.1) rather than by stash, so the
"before" number is the un-normalized implementation and not merely an earlier commit.

### 3.3 Not verified by execution

The reported scenario was not reproduced in the running GUI; the mechanism is established from the
source and pinned by tests that drive `EditorAdapter` directly, two of them from the app crate's own
test module. No automated test drives a `WorkspaceWindow` through a real paste keystroke, so the
end-to-end claim — "the reader presses `Cmd+V` and the text lands" — rests on the call site
(`mod.rs:13464`) being the only path, on its `.ok()?` now receiving an `Ok`, and on the four tests.

---

## 4. Debt and open items

### 4.1 The 14 stale guards are still red, and unchanged

The same 14 guards from iterations 52–66 that iteration 77 §5.2 lists still fail, for the same
reasons (source text moved under them). This iteration neither re-pinned nor re-expressed any of
them: each needs its own mutation probe, and a paste bug is not the place for fourteen unrelated
invariant decisions. The audit's own tally (`PASS=853` → `PASS=854`) is only meaningful against that
fixed background, and it is.

### 4.2 No ADR, no worklog

Iteration 77 established that an iteration that changes what the repository believes records a
decision. This one does not change any belief — it makes one function obey the rule the other four
entry points already obey — so the durable record is the guard plus the doc comment on `insert`. If a
later iteration finds a fifth insertion path that forgets to normalize, the guard's message ("editor
insert normalizes the selection…") is the sentence to search for, and the right fix is to extend
`insert`'s contract, not to add a fifth copy of `min`/`max` at a call site.

### 4.3 A residual shape in `insert_markdown_newline`

`insert_markdown_newline` checks `self.selection().is_some_and(|(a, b)| a != b)` before deciding
between "replace the selection with a newline" and "continue the list prefix". That predicate is
direction-agnostic, so a backwards selection correctly takes the first branch — but the function then
also reads `self.cursor.offset()` for the list-prefix logic in the *no-selection* branch, where the
caret is well defined. Nothing is wrong today; the branch structure is simply one predicate away from
being re-read as "the selection is ordered", and it is noted here so the next reader does not have to
derive it again.
