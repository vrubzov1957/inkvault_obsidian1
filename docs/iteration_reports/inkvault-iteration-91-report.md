# Iteration 91 report — a tab's colour becomes a stripe, the history popup gets a filter, and the caret lands where it says

**Date:** 2026-10-21
**Baseline:** `9b8db19` (iteration 90), clean worktree at the start.
- Status: DELIVERED — all ten reader items are closed and pinned by unit tests or source guards, and
  the reader's four follow-up defects are fixed **inside this same iteration** (§14): `Cmd+Z` reads a
  bounded stack of departed corrections (ADR-0162), the caret reveal is measured by the painted window
  (ADR-0163), the tab stripe is faded with the grounds re-floored at 6 L* (ADR-0164), and the closing
  quote — patched first via a vendored `gpui` (ADR-0161), then **reverted by the reader's decision**
  (ADR-0165): the upstream wrapping behaviour stays, because the caret defect mattered more than the
  vendoring cost. Item 8 (should the spelling dictionary live in a vault file) is research by the
  reader's own instruction and is answered in §8 with a recommendation, not code. The runtime checks
  that need a real window were still **not** measured from this session; §12 says so instead of
  implying otherwise.
**Scope:** the reader's ten-item block, then the reader's correction reports on it.

---

## Headline

| # | item | before | after |
|---|---|---|---|
| 1 | filter in the Git history popup | the popup listed every revision of the note with no way to narrow it; its timestamp is a **date**, not a name or a sha | the shared `FilterField` narrows by the painted date and by the subject, which the row now paints too; ↑/↓ step the list from the field; a query that matches nothing says so |
| 2 | tabs like Zed | every tab carried its colour as a wash of its own ground, so a labelled inactive tab was a different colour *and* saturation | every tab is the strip's ground, the active one the theme's lighter active surface, and the label is a **faded 1.5 px stripe** composited into the tab's own ground; vertical tabs keep the sidebar grounds and wear the same stripe on their inner right edge; every bundled theme's inactive ground was re-floored at 6 CIE L* on linear channels (ADR-0153, second round ADR-0164) |
| 3 | when was the last global commit | nothing said; the row only described the timer | `Last commit: 2026-10-21 18:42` (or "No commits yet"), read from Git itself and shown only where the timer is enabled |
| 4 | caret leaves the viewport on paste/Enter | the coarse and unpainted reveals moved by a distance, resolved through a lower-bound height summary, and landed short | both paths name a row index and travel it with the app's own nine-frame tween; the unpainted path answers against the **painted window** measured from the last frame, not a row count divided out of one estimated height (ADR-0156, second round ADR-0163) |
| 5 | `Cmd+Z` sometimes needs two presses | the veto consumed the record that named the words to suppress, so the next boundary re-landed the correction | the suppression happens inside `revert`, a refusal gives the record back — and the caret leaving pushes the record onto a **bounded stack** (32 entries), so a newer silent correction no longer evicts the one the undo will reach (ADR-0157, second round ADR-0162) |
| 6 | platform autocorrect vs sentence capitalisation | the `\|\|` chain stopped at a landed correction, and the correction itself never capitalised a sentence-opening word | the capital is part of the correction: one predicate, one case function, one edit, one undo entry |
| 7 | closing quotes wrap onto their own line | `gpui`'s `LineWrapper` records a break candidate at **every** non-word, non-space character — a closing quote included | **left upstream by the reader's decision** (ADR-0165): the vendored one-condition patch (ADR-0161) was built and then removed — the carrying cost of a forked dependency outweighs a detached quote on overflow; root cause and the trade in §7 |
| 8 | should the user dictionary be a vault file | the handbook fixes `<config_dir>/spelling-user-dictionary.json`, and a test pins it outside any vault | **research only** (as asked). §8: the trade, four shapes, and a recommendation |
| 9 | markdown-cleanup preview pairs unrelated lines | above the quadratic budget the whole hunk was paired index-for-index, so one deleted line shifted every later row | Myers names the equal lines and the runs between them are paired positionally — the block model VS Code uses — with a bounded trace |
| 10 | italic with spaces, and backslashes | any `*…*` was emphasis; a backslash was an ordinary character that still participated in matching | a delimiter must hug its text (a code span excepted); `\*` is a literal star, only an odd backslash run escapes, and the backslash is hidden until the caret touches what it protects |

---

## 1. Item 1 — the history popup's filter, and the question the reader asked with it

The reader asked to check *what* the row's `2026-10-21 18:42` is, so the filter could be organised
properly. It is the commit's **date**: `GitHistoryEntry::committed_at` holds Git's `%cI`
(`2026-10-21T18:42:11+03:00`) and `git_history_date_label` paints its first sixteen bytes. It is
neither a name nor a sha, and no row has ever shown either.

That answers the filter's question in two parts (ADR-0154):

- **Which form of the date is searchable.** The painted one. A reader who types `2026-10` or `18:42`
  is looking at the row; a reader who types `18:42:11` is not, and matching the raw timestamp would
  narrow the list by text no row displays.
- **Whether the subject is searchable too.** Yes — and then the row has to *paint* it. A filter
  satisfied only by invisible text narrows the list for a reason the reader cannot see, which is the
  defect this iteration would otherwise have introduced. The row now shows the date and then the
  subject beside it, the subject truncating rather than wrapping (a wrapped subject would shear the
  row heights apart).

`git_history_rows` is a pure projection: `&[GitHistoryEntry] + &str -> Vec<usize>`. Indices, not
entries, so a filtered row still resolves to the commit it previews, and the list's count, the
scrollbar, the empty states and the header's date range are all derived from the projection rather
than from `history_entries`. The two empty states are now distinct: "No commits for this note yet."
and "No revisions match the filter." — a query that matches nothing must not read as a note with no
history.

The field itself is `FilterTarget::GitHistory`, the sixth target of the one shared control: the caret,
the UTF-16 selection, the drag, the IME marked range, the clipboard and the clear cross are the same
code as the sidebar's. Two things it needed beyond a fifth copy of the boilerplate:

- `FilterTarget::COUNT` (and `ALL` sized from it). The window keeps `[Option<Bounds>; N]` and
  `[Option<usize>; N]` per target; a hand-written `5` in four places is a slot that silently belongs
  to the wrong field the day a seventh target arrives. A test asserts `ALL.len() == COUNT`.
- A focus rule that asks whether the surface still exists. The popup is dismissed by a click in the
  editor, by a restore, by leaving the note and by focus mode — none of which is a click on another
  field — so `filter_accepts_platform_input` resolves `GitHistory` against
  `git_history_open && focused`, and the three keyboard gates that the changed-files filter already
  closed now close for this field too.

↑/↓ step the list from the field (`step_git_history_preview`, now walking the *visible* rows). Without
that arm the footer's "↑/↓ previews revisions" would be false whenever the reader had typed.

## 2. Item 2 — a tab's colour is a stripe, and its ground answers only one question

The reader's sentence was precise: all tabs one colour — the strip's; the active one lighter; the
custom colour moved from the whole-tab wash to a few pixels along the top border **inside** the tab,
without growing its height; and no colour or saturation change while inactive.

That is a change of *what a ground means* (ADR-0153):

- `tab_ground(active: bool)` — no third argument. Inactive is `BG_TAB_INACTIVE`, which is also what the
  strip paints as its own ground, so an inactive tab disappears into the shelf; active is
  `BG_TAB_ACTIVE`, which every bundled theme already sets to the editor's ground, so the note
  continues into its tab. The theme contract that iteration 88 pinned is untouched, and
  `every_built_in_variant_keeps_the_tab_ground_contract` still passes.
- The label is `tab_label_stripe(color)` — the swatch itself, full opacity, no blend — painted as an
  absolutely positioned child, `TAB_LABEL_STRIPE_WIDTH` (2 px) tall, inside the tab's top edge. A
  border would have added height; a child cannot. It is painted before the label so a narrow tab clips
  the name rather than the colour.
- `TAB_LABEL_TINT_ALPHA`, `TAB_LABEL_TINT_ALPHA_ACTIVE` and `tint_tab_ground` are **deleted**, not left
  unused: an unused tint function is an invitation to bring the wash back. The audit's iteration-64
  guard was rewritten to the new rule rather than deleted (it now asserts the absence of the tint as
  well as the stripe), because the claim it protects — "one helper decides a tab ground" — is still
  the point.
- Vertical tabs: `vertical_tab_ground(active)` keeps the sidebar pair (`BG_SELECTED` / `BG_SIDEBAR`)
  it borrowed in iteration 88, and the label is a 2 px stripe on the **inner right edge**, right of the
  close cross. The two orientations now say the same thing the same way: the ground says *where the
  tab is*, the stripe says *which tab it is*.

## 3. Item 3 — the last commit is Git's answer, and Settings asks for it

Three ways to answer "when was the last global commit", and only one is a fact (ADR-0155): remembering
the instant this app last committed (wrong the first time the reader commits from a terminal, and lost
on restart), reading the workspace's Git state (the Settings window is a separate entity with its own
event loop — that is the defect ADR-0122 already named for the repository-size row), or asking Git.

`git::head_commit(root)` runs `git --no-optional-locks log -1 --format=%cI` and returns
`Ok(None)` for a repository with no commits yet ("does not have any commits yet" / "bad default
revision") rather than an error. `%cI` is deliberately the same form `history_file` already asks for,
so the Settings row and the history popup cannot disagree about a date; both label it through
`git_history_date_label`.

`last_commit_clause` answers `None` when the interval is `0` — the reader asked for the fact *where the
timed commit is enabled*, and a sentence about a timer that is off is noise — and `None` when Git has
not answered, because "unknown" and "never" are different facts. The row then reads
`Last commit: 2026-10-21 18:42.` or `No commits yet.` The read is spawned on the background executor
the way the repository-size read is, and the cached answer is dropped when the interval changes so the
next paint re-reads it.

## 4. Item 4 — the reveal that landed short

Both halves of the report were one defect (ADR-0156). `reveal_active_caret`'s coarse and unpainted
paths moved the viewport with `ListState::scroll_by(px(delta))`, and `editor_page_math.rs` had already
documented why that call is wrong here (ADR-0104): `scroll_by` resolves a distance through the list's
measured-height summary, and a virtual list measures only what it paints — every block between the
document start and a far target counts as zero height, so the summary is a **lower bound** and the
move lands short. Eight lines typed with `Enter` is exactly a far target.

`reveal_landing_offset(target_ix, delta, row_height, viewport_height, margin_rows) -> Option<ListOffset>`
turns the answer into a row index: downward, the row arrives at the bottom of the window with
`CARET_REVEAL_MARGIN_ROWS` rows below it; upward, at the top with the margin above. The landing travels
through `request_animated_editor_scroll_to_offset` — the app's own nine-frame tween — which is the
"without the app's own animation" half of the report. `request_animated_editor_reveal` refuses to
re-queue a landing that is already queued, because the reveal re-asks every frame and a tween restarted
every frame is a tween that never moves.

One `scroll_by` survives, and its comment says why: the **shaped** path only runs when the caret's own
block has a current shaped layout, i.e. the block is painted and therefore measured, and its delta is a
sub-row correction — animating a few pixels would be a flicker, not a scroll.

## 5. Item 5 — the veto now happens where the record is consumed

Two iterations failed to fix "`Cmd+Z` sometimes needs two presses", and this one found a second route
rather than re-fixing the first (ADR-0157). `SpellingState::revert` *took* `self.applied` — the record
that names the words a veto has to suppress — and returned. `on_edit` then had nothing to suppress
from, so the next boundary recomputed the same plan, its textual guard matched again, and the
correction re-landed within a second.

The suppression now happens inside `revert`, before the record is dropped, over
`applied.suppressed_words`. A refusal (`Policy`, `Document`) or a no-op gives the record **back**: the
correction is still on screen and still undoable, so dropping the record was the wrong half of the
iteration-90 rule "a locked editor refuses the revert". That rule's test is renamed
(`a_locked_editor_refuses_the_revert_and_keeps_the_record`) and its assertion inverted, and the
superseding ADR quotes the old rule verbatim.

This is a state rule proved by tests, not a reproduction: this session cannot drive a macOS window, so
the keystroke sequence itself is not measured here (§10).

## 6. Item 6 — the sentence rule runs inside the correction

`after_spelling_edit` asks three plans in one chain:

```
apply_layout_plan || apply_system_plan || apply_capitalization_plan || accept_spelling_proposal
```

`||` short-circuits. A landed system correction therefore **ends** the chain, and the capitalisation
pass never runs — which is exactly the reader's "when the platform autocorrect fixes the sentence
opening word, the capital is not applied; without a platform correction it works". And the correction
itself only capitalised when the *source* word already was.

The fix is not a fourth `||` (ADR-0158). The capital becomes part of the correction:

- `word_opens_sentence(source, word_start)` is one public predicate: the word opens its own line or
  follows nothing but a list marker (`line_prefix_opens_block`), or the text before it — closing quotes
  and brackets stripped — ends a sentence, with no digit before the punctuation. `capitalization_plan`
  now calls it instead of its own inline copy.
- `suggestion_with_owed_case(suggestion, word, opens_sentence)` capitalises when the word opens a
  sentence **or** the reader capitalised it, through the existing `with_initial_capital`, which knows
  how to skip decoration (`«потом` → `«Потом`).
- `system_plan_from` calls it, so the correction arrives capitalised: one edit, one undo entry.

Writing the tests surfaced a genuine ambiguity worth recording: `2.` is a list marker at the start of a
line and a decimal or an enumeration after a word. The predicate answers "opens a block" for the first
(the rule `line_prefix_opens_block` has always applied) and "not a sentence end" for the second, and
the test now pins **both** readings instead of the one the first draft assumed.

## 7. Item 7 — the closing quote, and why this is reported rather than patched

The report: closing quotes, `"` included, wrap onto the next line and detach from their word.

**Root cause, in the pinned dependency.** `gpui 0.2.2`, `src/text_system/line_wrapper.rs`,
`LineWrapper::wrap_line`'s character arm:

```rust
if Self::is_word_char(c) {
    if prev_c == ' ' && c != ' ' && first_non_whitespace_ix.is_some() {
        last_candidate_ix = ix;                 // after a space: a word starts here
        last_candidate_width = width;
    }
} else {
    // CJK may not be space separated, e.g.: `Hello world你好世界`
    if c != ' ' && first_non_whitespace_ix.is_some() {
        last_candidate_ix = ix;                 // ← every non-word, non-space char
        last_candidate_width = width;
    }
}
```

and `is_word_char` (lines 168–192) is ASCII alphanumerics, Latin-1/Extended-A/B, Cyrillic, and the
punctuation `- _ . ' $ % @ # ^ ~ , = :` — a closing `"` (U+0022), `»` (U+00BB), `”` (U+201D) and `)`
are **not** in it. So the wrapper records a break opportunity *before* the quote, and when the line
overflows it breaks at `last_candidate_ix`, i.e. between the word and its quote. Every editor the
reader compared against follows UAX #14, where a closing quote attaches to the character before it and
the break opportunity is *after* it.

InkVault cannot reach this predicate: `shape_line` → `TextSystem` → `LineWrapper` is the only path, and
the app calls it from `editor_shaping.rs`, `editor_render.rs` and `text_measure.rs`.

**Option A — patch `gpui` (recommended).** A `[patch.crates-io]` entry pointing at a fork with one
change: treat closing punctuation as a word character in that `else` arm, or move the candidate to
*after* the character. Cost: the crate is ~8 MB of source, the patch has to be re-applied on every
`gpui` bump, and `crates/core/src/display_map/table.rs::is_word_char` — a deliberate mirror of this
predicate, documented as such — must move with it or the table's min-content widths stop matching where
the wrapper actually breaks. Benefit: one predicate, and every surface that shapes text gets it.

**Option B — own the wrapping.** Shape with `unicode-linebreak` and hand `gpui` pre-broken rows.
Cost: InkVault then owns hanging indents, `MAX_INDENT`, and the row geometry that
`ShapedLine`/`WrappedLineLayout` currently provides — and the caret hit-testing and scroll arithmetic
built on top of it. That is a subsystem, not a fix, and it would have to agree with the mirror in
`table.rs` as well.

**Recommendation:** Option A, as its own iteration, with the fork's diff being the predicate and
nothing else. Vendoring a dependency to change one line is a decision the reader should take
deliberately; taking it silently inside a ten-item iteration is how a repo acquires a fork nobody
remembers the reason for.

**Addendum, second round.** Option A was in fact taken inside this iteration — the crate vendored,
the one condition patched (ADR-0161) — and then reverted on the reader's review (ADR-0165): the
detached quote on overflow is acceptable, and a permanently vendored dependency (a carried tree, a
manual merge on every bump, and a mirror predicate in `display_map::table.rs` that would have to
move in step with the patch) is not the price for it. The caret defect, which the reader named as
the one that mattered, was fixed in the same round entirely inside `reveal_active_caret` and does
not depend on the wrapper's break set in any way. The behaviour is upstream's now, and the audit
guard pins the absence of the patch, not its presence.

## 8. Item 8 — should the spelling user dictionary live in a vault file? (research)

**What is true today.** The handbook (§8.8) fixes the file as
`<config_dir>/spelling-user-dictionary.json`, schema 1, lowercased words, 5 000 entries, written
atomically the way `settings.json` is. The code follows it: `user_dictionary_path()` is the only place
the path is computed, `claimed_words()` is what the pass skips, and a test
(`the_user_dictionary_lives_outside_any_vault`) asserts the path is not inside a vault. The doc comment
states the reason: *the list is a preference about the reader's language, not a note, and putting it in
a vault would sync it into every clone of that vault and let a note's content decide what the
spell-checker accepts.*

**The case for a vault file** is real and it is portability:

- The vault is the unit the reader syncs. A list of their proper nouns and domain terms is exactly the
  thing that must travel with the notes that use them, or every new machine re-underlines the same two
  hundred words.
- Two vaults legitimately accept different words (work and personal). One global list is a compromise
  in both directions.
- It is inspectable and diffable beside the notes, and a reader who syncs by Git sees it in history.
- Precedent exists: VS Code's per-workspace word list, cSpell's `cspell.json` in the repository, and
  the editor this app imitates, which keeps its own configuration beside the vault rather than in the
  notes.

**The case against** is what the current comment says, and it is stronger than it first looks:

- **The app would write into the notes tree.** Every "Add to dictionary" is a write. That file appears
  in the file tree, in the search index, in the vault's Git history — polluting the diffs the reader
  reviews — and in the markdown-cleanup plugin's change list, which would offer to "clean" it.
- **Sync conflicts.** The file is written whole (the handbook requires it), so two machines produce
  `spelling-user-dictionary (conflicted copy).json`. The config directory is per machine and has no
  merge semantics to lose.
- **A note deciding what the checker accepts.** Anyone who can write to a shared vault can add words
  and silence the underline. Out of reach is a property worth keeping.
- **A vault is movable and can be read-only.** The path is a setting; a dictionary keyed to it needs
  migration, and a vault opened from a read-only medium cannot accept the write at all.
- **The handbook is frozen.** Any of this lands as a new ADR with `Supersedes:` and a quote, plus a
  migration and a conflict policy — not as an edit.

**Four shapes, honestly compared:**

| shape | portability | writes into the vault | conflicts | cost |
|---|---|---|---|---|
| A. config dir only (today) | none | no | none | zero |
| B. vault file only | full | every add | whole-file conflicts | path migration, read-only vaults, index noise |
| C. config dir + **per-vault overlay**, union on read | full for the words that matter per vault | only when the reader picks "add to this vault" | rare (the overlay is small and rarely touched) | a second source, a merge rule, one Settings affordance |
| D. vault file, exported/imported by hand | on demand | never implicitly | none | a manual step the reader will forget |

**Recommendation: C, later, and not in this iteration.** Keep the global dictionary as the authority
(the reader's language, machine-independent, never in the notes), and add a per-vault overlay read from
the vault's own configuration area — `<vault>/.inkvault/spelling-dictionary.json` — merged as a set
union at load. The reader chooses which list a word joins; nothing is written into the notes tree
unless they ask for it, and the global list remains the fallback when the overlay is missing or
unreadable. B is the shape the reader's question implies, but it makes every add a write into the
vault, which is the one thing the current design was careful about.

The change would touch four places, none of them large: `user_dictionary_path()` becomes a pair of
paths, `load_user_dictionary` unions them, `save_user_dictionary` writes the one it was asked for, and
the Settings field states which list it is editing.

## 9. Item 9 — the preview's pairing, and where the algorithm belongs

The reader's report was that the side-by-side change pairing in the `markdown-cleanup` preview is
sometimes "completely inappropriate". The cause was a fallback: `align_middle` ran a quadratic LCS
below `PREVIEW_ALIGNMENT_CELL_LIMIT` (250 000 cells) and, above it, paired the whole hunk
**index-for-index**. One deleted line then made every later row compare two unrelated lines — a shift,
not a diff (ADR-0159).

How VS Code does it, and what is now implemented: a line-level diff names the equal lines, and the runs
*between* them are paired positionally, emitting a gap on whichever side runs out first. That is the
block model `git diff` also uses, and it keeps the preview's original promise — one row per change —
without the shift. `myers_matches` is Myers with a bounded trace: cost is `O((N+M)·D)` and the trace
`O(D²)`, so `PREVIEW_ALIGNMENT_MAX_EDITS` (1 024) caps it; a hunk that rewrites every line has no better
pairing than one-for-one, which is what `unwrap_or_default()` falls back to. The cell limit survives
only as the point where the quadratic variant is cheaper than Myers' bookkeeping on a tiny hunk.

**Host or plugin?** Host. The preview is built in `crates/app/src/plugins/transform.rs` — the plugin
returns a validated edit plan, the host owns the diff, the rows and their geometry — so the alignment
belongs where the rows are made. Putting it in the plugin would have meant the plugin shipping a diff
implementation and the host a second one for its own preview.

## 10. Item 10 — flanking, escapes, and the two rules that met

Two reports about one function, `display_map::builder`'s delimiter matching (ADR-0160).

**Flanking.** `project_delimited` matched any `*…*`, so `a * b * c` was italic — arithmetic, or a
footnote mark, rendered as emphasis. The rule now matches every other editor: the opening delimiter may
not be followed by whitespace and the closing one may not be preceded by it. A **code span is the
exception** — `` ` code ` `` is a code span in CommonMark and in every renderer — so the backtick keeps
its old rule, and the exception is a `marker != "\`"` in one condition with a comment saying why.

**Escapes.** A backslash was an ordinary character: it stayed visible and still took part in delimiter
matching, so `\*b\*` was a backslash, then emphasis. Now:

- `is_escaped` counts the run of backslashes before an offset; only an **odd** run escapes, because two
  are one literal backslash and then a delimiter — CommonMark's rule and the one a reader types by
  hand.
- `escaped_character` protects ASCII punctuation only: `\n` as two characters is a backslash and an
  `n`, not a newline, and must stay text.
- `project_escape` pushes the backslash through `push_marker_or_hidden` — **hidden, not deleted** — so
  the visible text is the escaped character, the source/visible mapping still lands a click on the right
  byte, `construct_end_at` can name the pair, and the caret touching the escaped character brings that
  one backslash back.
- `next_special` learned `\\`, without which a plain-text run would swallow the backslash and
  `project_escape` would never be reached.
- `find_closing_delimiter` refuses an escaped candidate, so `*a \*` has no closing delimiter and closes
  nothing.

Three golden tests pin it: `a_delimiter_separated_by_spaces_is_not_emphasis`,
`a_backslash_escapes_its_character_and_returns_on_reveal` (which also asserts that the *untouched*
escape stays hidden), and `an_escaped_star_cannot_close_emphasis`.

---

## 11. Gates

All four gates were run from this session on `9b8db19` + the working tree, after the second round
(including the vendoring and its reversal).

| gate | command | result |
|---|---|---|
| source audit | `bash ./scripts/source-audit.sh` | **PASS=953 FAIL=0** in 28 s; baseline `9b8db19` is `PASS=944 FAIL=0`, and 953 − 944 is exactly the nine guards this iteration added (eight in the first round, the ADR-0165 reversal guard in the second), so nothing that passed before fails now |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **`EXIT=0`**. The first run was `101`: `clippy::assertions_on_constants` on the stripe-width test, which is right — the width is a compile-time constant — so the assertion became a `const { assert!(..) }` block |
| formatting | `cargo fmt --all --check` | **`EXIT=0`** after one `cargo fmt` pass over the second round's spelling/loader/helper edits |
| tests | `cargo test --workspace --locked` | **1 099 passed, 0 failed, `EXIT=0`** |
| `cargo check --workspace --all-targets` | after the reversal | **`EXIT=0`** against the registry `gpui` — the painted-window reveal holds without the vendored patch |
| `cargo deny` | — | **not run**: the tool is not installed on this host, so it is reported absent rather than passing |

The audit's first run on the first-round tree was `PASS=939 FAIL=13`; §11.1 is what those thirteen
were and why every one of them was a correct failure. The second round added its own failures, all
of them guards pinning text the round had changed; they were re-pinned to the rule their ADR states,
and the probe (§11.2) proves the rewritten set non-vacuous.

### 11.1 Guards this iteration had to update

Thirteen existing guards failed on the first audit run, and every one of them failed for an honest
reason: a guard pins source text, and this iteration changed that text. None was deleted; each was
rewritten to the rule its ADR states.

| guard | why it failed | what it pins now |
|---|---|---|
| Git history has keyboard preview and read-only cancel | `gq -A250` counted lines from the start of `render_git_history_popup`; the filter field and the empty state pushed `git-history-cancel-preview` past it | the function itself, sliced to its own end |
| Git history commit action is conditional on active-file changes | same byte window (`-A260`) | same, sliced |
| Git history active snapshot is visibly selected and stats are right-aligned | same byte window (`-A170`) | same, sliced |
| Git history header collapses same-day range to one date | same byte window (`-A230`) | same, sliced |
| Git history rows occupy the full list width | same byte window (`-A120`) | the row from its id down, sliced |
| Iteration 49 a git worker result can never index a list past its snapshot | the row now degrades twice: through the projection, then into the snapshot | `indices` **and** `entries.get(*entry_ix)`, with the no-raw-index greps unchanged |
| Iteration 55 the sidebar name filter is a real field over the names on screen | `handle_filter_key` gained `cx` (the popup's list is stepped from the field) | the whole call with its new argument |
| Iteration 58 one filter builder serves both list surfaces with distinct ids and slots | `ALL: [Self; 5]` became `ALL: [Self; Self::COUNT]` | `COUNT == 6` and the array sized from it |
| Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the accent padlock | `bg(tab_ground(active, tab_color))` became `bg(tab_ground(active))` | the ground through the helper **and** the stripe as the label |
| Iteration 79 a single newline and a list marker open a block through one shared rule | the `let opens_sentence = …` binding moved into `word_opens_sentence` | the refusal that consumes the answer, the predicate, and the block question inside it |
| Iteration 80 the font filter is the shared FilterField with the workspace field geometry | `ALL: [Self; 5]` again | `COUNT == 6` and the array sized from it |
| Iteration 87 every bundled theme keeps the tab ground contract | it named the retired tint test and asserted `TAB_LABEL_TINT_ALPHA` exists | the new stripe test, and that the tint is **absent** |
| Iteration 87 / 88 the vertical list and the strip stand on their own grounds | both pinned `vertical_tab_ground(active, tab_color)` / `.bg(BG_SIDEBAR)` / `.bg(BG_EDITOR)` | the helper with one argument, the pair inside the helper, and the strip on `BG_TAB_INACTIVE` |

Four of these were byte-window guards (`gq -A<N>`), and this is the second iteration in which the
window was the thing that broke. They are function slices now, which is what the rest of the audit
already does.

The second round rewrote eight more, all for the same honest reason — a guard pins source text and
the round changed it: the two remaining caret byte-window guards became function slices (the
inserted `editor_painted_window` helper cut both `gq` windows), the veto guard's `retain`
assertion broke on a line wrap and now pins the dedup predicate itself, the theme guard named the
retired stripe test, and the stripe/landing guards were rewritten to the faded stripe and the
painted-window landing. One new guard was added for the vendoring and then rewritten to pin its
reversal (ADR-0165).

### 11.2 The probe

`guard_probe.py` was run over `cases.iteration-91.json` — 31 cases covering the eight new guards and
the thirteen rewritten ones. **First run: 31/31 non-vacuous.** There were no holes to find, which is
the one place this iteration's evidence is weaker than a run that starts red: a case list written
after the guard already passes can only prove that the mutation is reachable, not that it was hard to
reach. Each case mutates the exact construct the guard names (the count constant, the format string,
the call with its argument, the predicate's `if`, the stripe's width, the report's own existence), and
the harness checks clean → mutated → restored for each.

One older case list needed a line changed: `cases.iteration-79.json` pinned
`line_prefix_opens_block(&before[line_start..word_start])`, the call this iteration moved. Its anchor
now names the call inside `word_opens_sentence`. That list still carries two dead anchors from a later
rename of `editor_scrollbar_frame_units` (13/15 non-vacuous), which predate this iteration and are left
for whoever owns that rename. `cases.iteration-64.json` is a historical artefact: it addresses
`crates/app/src/ui/window.rs`, a file the iteration-68 module split removed, so its tab cases cannot run
at all; the guard they name is covered by `cases.iteration-91.json` instead.

A second list, `dist/cases.iteration-91b.json`, covers the guards the second round rewrote: nine
cases over the veto stack (capacity, dedup predicate), the linearised L* floor, the vertical faded
stripe, the downward landing, the painted-window path (breaking both the landing guard and the
iteration-38 navigation guard at once), the after-edit projection gate, the manifest patch section,
and the reversal ADR's acceptance status. **First run: 9/9 non-vacuous.**


---

## 12. What is not done, and what is not verified

1. **The closing quote is accepted behaviour, not a pending fix.** The defect is in `gpui 0.2.2`'s
   `LineWrapper`; §7 gives the exact source. The vendored patch was built and then removed on the
   reader's decision (ADR-0165 supersedes ADR-0161) — a detached quote on overflow is the price the
   reader chose to pay rather than carry a forked dependency.
2. **Item 8 is not implemented**, by instruction. §8 is the research.
3. **No runtime verification.** This session has no window: typing eight lines with `Enter`, the
   `Cmd+Z` sequence that re-applied a correction within a second, the platform-autocorrect hand-off,
   and the tab stripe's appearance were all reasoned about and pinned by unit tests and source
   guards, but not watched. The same limitation is stated in iterations 89 and 90.
4. **The veto hardening is a state rule, twice over.** The single-slot eviction was closed by the
   bounded stack (ADR-0162), and the stack answers the record the undo actually restored — but
   "sometimes" in the reader's report has now meant two different defects in two iterations; a third
   route, if one exists, is not excluded by these tests.
5. **The plugin crates are outside the workspace.** `plugins/read-aloud` and `plugins/markdown-cleanup`
   carry an empty `[workspace]`, so `cargo test --workspace` does not cover them. Item 9 changed the
   **host**, so nothing in the plugin changed this iteration and its own `just` gates are unaffected.

---

## 13. Decision records

| ADR | rule |
|---|---|
| 0153 | a tab's colour is a stripe, and its ground answers only the active flag (supersedes ADR-0131's colour-label bullet and ADR-0081's tint) |
| 0154 | the Git history popup's filter compares what its rows paint |
| 0155 | the last commit is Git's answer, and Settings asks for it |
| 0156 | a caret reveal lands on an index, and travels with the tween |
| 0157 | the veto is recorded where the record is consumed (supersedes iteration 90's "a locked editor refuses the revert and drops the record") |
| 0158 | the sentence rule runs inside the correction, not after it |
| 0159 | a large hunk is aligned by a diff, and the cell limit bounds the diff |
| 0160 | emphasis needs flanking, and a backslash escapes |
| 0162 | the veto reads a stack of departed corrections, and answers the record the undo restored (supersedes the one-slot clause of ADR-0157) |
| 0163 | a reveal is measured by the painted window (supersedes the row-count clause of ADR-0156) |
| 0164 | a tab stripe is faded, and the tab grounds are six points of L* apart (supersedes the stripe clause of ADR-0153 and the 4/255 channel floor) |
| 0161 | *(superseded within the iteration)* the line breaker is vendored, and a closing mark is glued to its word — kept as history |
| 0165 | the line breaker stays upstream, and the closing mark is left where upstream puts it (supersedes ADR-0161) |

---

## 14. Second round — the reader's four corrections, and one reversal

The reader tested the first delivery and reported three items still broken plus two tab corrections.
All landed inside the same iteration.

**1. `Cmd+Z` needed two presses, again (ADR-0162).** The first round made the caret's departure
*remember* the correction — but the memory was **one slot**. Accept a correction, start typing a
different word, undo into the previous correction: a newer silent correction had evicted the older
record, so the undo reached it with nothing to recognise, the deferred apply re-landed it, and only
the fresh record made the second press work. `departed` is now a bounded stack (`VecDeque`, 32
entries, newest first, one entry per correction by range + correction), and the veto answers **the
record the undo actually restored** — the one whose original stands and whose correction is gone —
not merely the newest one.

**2. The caret landed out of view on paste/Enter (ADR-0163).** The first round moved both coarse
paths onto row-index landings, but the *unpainted* path still decided "already visible" by dividing
the viewport height by one estimated row. On a note that soft-wraps, the viewport holds fewer blocks
than that quotient — so a caret just below the fold was declared settled, the request cancelled, and
the caret stayed outside no matter how long the reader typed. The landing is now decided by the
**painted window** measured from the last frame (`editor_painted_window`: the block-index range the
previous prepaint actually drew, and how many of those blocks fit *whole* inside the viewport, with
overdraw past the fold excluded): a caret inside it is settled, one below arrives at the bottom with
the margin kept above it, one above at the top. This fix is entirely in InkVault's code and is
independent of the line-breaker question below — it holds against the registry `gpui` build.

**3. The tab stripe (ADR-0164).** Two corrections: the active tab's ground was too close to the
strip on dark themes — every bundled theme's `tab.inactive_background` was re-floored at **6 points
of CIE L\***, computed on linearised sRGB channels with a small rounding slack; and the stripe the
reader asked back is a *hint*, not a highlight — 1.5 px, composited into the tab's own ground at
0.28 alpha inactive / 0.62 active (still visibly stronger, exactly as asked: "we hint at it so the
reader can find it fast, without demanding attention"), on the **line** rather than the ground.

**4. The closing quote — vendored, then reverted (ADR-0161 → ADR-0165).** The wrap defect was fixed
by vendoring `gpui 0.2.2` with a one-condition patch (`vendor/gpui/`, `[patch.crates-io]`), and the
fix worked. The reader then weighed the trade and chose upstream: the carrying cost of a forked
dependency is not worth a detached quote on overflow, and the caret defect above was the one that
mattered. `vendor/` is deleted, the patch section is gone, and the audit guard pins the *absence*.
ADR-0161 stays accepted as history; ADR-0165 quotes the clause it replaces.
