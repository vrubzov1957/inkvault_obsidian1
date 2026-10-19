# InkVault — iteration 85 working notes

**Date:** 2026-10-20
**Baseline:** `f106151` (iteration 84 audit stripes), clean tree.
**Scope:** two reader reports about Markdown correctness — smart paste that must match Obsidian, and a
link that is painted half-way.

---

## The assignment, numbered, with a verifiable finish line

1. **Smart paste must be Obsidian-quality.** The reader supplied the same rich clipboard converted
   by three programs: `ins-obsidian.md` (the reference), `ins-ink.md` (ours) and `ins-sublime.md`
   (bare Sublime Text, i.e. the plain-text flavour). Known defects: bold comes out as `****`, and
   Obsidian escapes more than we do. Code blocks must keep their indentation and must not gain any.
   Finish line: our conversion of the captured payload equals `ins-obsidian.md` line for line, and
   every difference that remains is named and justified.
2. **A square bracket that falls out of a link.** `[[1](https://…)]` is displayed as `[1]` with the
   second bracket in body colour instead of link colour; the same for
   `[[1](url1), [2](url2)]`. Finish line: the run painted as a link is exactly the link label, and a
   test pins the styling (not just the visible text).

Process as usual: this worklog, an ADR per decision that changes a rule, CHANGELOG, an iteration
report, and all four gates.

---

## 0. Evidence first

The clipboard still carried the exact payload, so it was captured rather than reconstructed:

```
osascript -e 'the clipboard as «class HTML»'   -> tmp/clip-iteration85.html  (62 480 bytes)
pbpaste                                        -> tmp/clip-iteration85.txt   (6 484 bytes)
```

The payload is a Google AI summary pasted out of Chrome, which is a useful stress case: it uses
`<strong><span style="font-weight:700">` for bold (two nested bold sources), anchors whose text is
bold, an inline `<pre>`-less code block, and citation lists of the shape `[[1](url), [2](url)]`.

`diff -u ins-obsidian.md ins-ink.md` — **two defects only**, everything else already matches:

| # | Obsidian | InkVault |
|---|---|---|
| 1 | `**Да, вы абсолютно…**` | `****Да, вы абсолютно…****` |
| 2 | `**[Godot AI (by dlight)](url)**` | `[******Godot AI (by dlight)](url)******` |
| 3 | `…/Godot_\(game_engine\)` | `…/Godot_(game_engine)` |
| 4 | `- ****Godot MCP Runtime****` | same shape, one more `**` than Obsidian |

The code block, the lists, the horizontal rules, the plain paragraphs and the `[[1](url), [2](url)]`
citation lists are already identical to Obsidian's output — including the indentation inside the
fence. So item 1 of the assignment is narrower than it looked: **no rework of the code-block path**,
three specific inline defects.

### Why `****` happens

`open()` reads the CSS of a `<span>` and opens a delimiter for it, and separately opens one for
`<strong>`/`<b>`. Google Docs writes both around the same text:

```html
<strong><span style="font-weight: 700">Да, вы абсолютно…</span></strong>
```

Two frames, each writing `**` → `****`. The bold *link* case is worse: three nested bold sources
open their delimiters lazily at the first text, which happens *after* the anchor's `[` was written
eagerly, so the openers land inside the link label and close after `](url)`:

```
[******Godot AI (by dlight)](url)******
```

which is not even valid Markdown — the label swallows the `**`.

### Why the bracket is half-painted

`crates/core/src/display_map/builder.rs::project_markdown_link_or_image` is a hand-written scanner.
For `[[1](url)]` it takes the **first** `[` as the opener, then the first `](` and the first `)`:

- label = `[1` (link style), destination hidden, and the trailing `]` left as body text.

CommonMark opens the link at the **second** bracket (the `]` after `1` closes that inner opener), so
the correct reading is `[` text + link `1` + `]` text. `tree-sitter` agrees with CommonMark — dumped
with the real grammar:

```
"["           0..1
"inline_link" 1..25  "[1](https://example.com)"
  "link_text" 2..3   "1"
"]"          25..26
```

So the display map's scanner is the only place that disagrees, and it disagrees in the direction the
reader described.

---

## 1. Paste: three fixes, one model

**The model.** An emphasis element now writes **only the part of its style that is not already in
force**. `HtmlMarkdown` carries the resolved style (`highlight`, `strike`, `bold`, `italic`) next to
the frame stack; `InlineStyle::added_over(outer)` is what an element contributes, `resolved_over`
computes the state after it opens, and each frame remembers the style from before it opened so
`close_emphasis` restores it. An element that adds nothing still pushes a frame — skipping it would
desynchronise open/close for every ancestor — but that frame writes no delimiter.

`==` moved into the same model (it was a literal marker pair), because `<mark><strong>…</strong></mark>`
is a real nesting. Inline code stays a literal marker: no publisher restates `` ` `` in CSS, and
`<code><code>` is not a shape that occurs.

**The order.** Delimiters are still written lazily at the first content, so the iteration-15
whitespace rule survives. The anchor's `[` is written eagerly, so `open("a")` now places the held-back
space and flushes pending openers **before** the bracket. That is the whole `**[label](url)**` fix.

**The escaping.** `escape_link_destination` escapes `(` and `)` in the destination only. A destination
with an unescaped parenthesis is not merely unescaped, it is wrong: the link ends at the first `)` and
the rest of the URL becomes text. Link *labels* keep their parentheses as ordinary text.

**Result.** The captured payload now converts to a file that is `diff`-identical to `ins-obsidian.md`
(62 480 bytes of HTML → 46 lines, byte for byte). No change was needed to the code-block path, which
already preserved the fence, the two lines and the column padding inside them.

**Tests.** `rich_clipboard::obsidian_parity_tests`, eight cases, one per shape: a restated bold, a
restated bold between two runs, a bold link, a space before a bold link, emphasis *inside* a label
(the fix must not push it out), parentheses in a link destination, parentheses in an image
destination, and a `<pre>` block's padding and line count.

**Probes.** Each of the three fixes was reverted alone: `added_over`, the flush before `[`, and the
destination escaper each turn exactly their own test red and nothing else.

## 2. The bracket

`project_markdown_link_or_image` is a hand-written scanner that runs on every visible line instead of
using the syntax tree. It took the first `[` as the opener; CommonMark takes the innermost unmatched
one. `label_brackets_are_balanced` now disqualifies an opener whose label leaves a `[` unclosed, the
scan advances one byte, and the inner bracket is found.

The visible text is `[1]` either way — that is why the defect survived review: only the styling was
wrong. So the tests assert the **runs**, not `visible_text()`: the link-styled run must spell exactly
the label, and the leading bracket must be `TextStyleId::Body`. A test on the text alone would have
passed before the fix.

Three golden tests: the single link inside literal brackets, two links inside one bracket pair
(asserting the link runs spell `12`), and a balanced-bracket label that must still be a link.

**Probe.** Removing the check turns the first two red and leaves the third green — the probe
distinguishes the fix from an over-fix.

## 3. The auto-commit: the reader added a third item mid-iteration

While the paste work was being finished the reader reported a third thing, about the vault rather
than the converter: *"Коммиты во время автокоммит режиме фоновом делаются и для пустых изменений —
когда нет изменений. Можно пропускать коммиты во время автокоммита для файлов которые не
изменились."* Then, in the same thread, the scope: *"по умолчанию коммитим md и центральный json,
добавляем пункт в настройки какой включает автокоммит медиа, и если не сложно задействуем для медиа
git-lfs"*.

### Reconnaissance

The vault they named (`/Users/user/Desktop/1212`) is the evidence, and it separates two faults:

```
$ git log --oneline | wc -l            # 15 commits with no note in them
a24033a InkVault automatic commit   -  -  .inkvault/.DS_Store
2364f70 InkVault automatic commit   4  4  .inkvault/vault.json
61a289e InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: true -> false)
ee5bbd4 InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: false -> true)
…
461634e InkVault staged changes   186  0  .inkvault/vault.json
```

1. **The snapshot was unfiltered.** `commit_all` staged every row Git reported; a theme pick rewrites
   one line of `.inkvault/vault.json` and the next tick recorded it. `.DS_Store` came the same way.
2. **A status row is not a change.** `git status` says a path *may* differ; the index says whether it
   does. A byte-identical rewrite leaves the index equal to `HEAD`, and the old code turned that into
   `There are no staged changes to commit` — an error for a timer the reader never started.

I also asked one question rather than guessing, because the answer changes what a restore can
promise: *what should the timer commit besides notes and the vault config?* The reader chose
**"Заметки + vault.json, картинки вручную"** — which is what shipped.

### Work

- `AutoCommitScope { NotesAndConfig, NotesConfigAndMedia }` is a parameter of `commit_all`, filled
  from the new `AppSettings::git_auto_commit_media` at the moment the tick fires.
- `auto_commit_keeps(path, scope)` answers in three steps: OS junk never (by whole file name, so a
  note named `desktop.ini` is still a note); the vault config, `.inkvault/trash/**` and every `.md`
  always; everything else by scope.
- After `git add`, `staged_changes_exist` asks the index. Nothing staged → no commit, and
  `CommitOutcome::notice()` returns `None`, so the timer stays silent.
- Settings row **Media in automatic commits — Off/On** on both surfaces (the settings window and the
  in-window overlay), directly under the interval, with the trade named in its help text.
- The trash keeps its iteration-83 promise: a rescued copy is committed whatever its extension, which
  is why "notes only" is not the rule.

### Verification

- Seven tests in the app crate and one in core: `.DS_Store`-only tick writes nothing and leaves the
  row dirty; config is committed when it changed and an idle tick is silent; a picture waits for the
  scope and is committed when the reader asks; a trashed picture travels under the default scope; a
  script committed under the media scope does not configure LFS; the settings preference defaults off
  and reads as off from an older file; the index probe answers both ways.
- Four new guards, each proven non-vacuous by mutation:
  `auto_commit_keeps` returning `true` up front → red; the `staged_changes_exist` probe removed →
  red; the settings row id changed → red; the `.gitattributes` staging removed → red.
- The existing trash tests, which drive `commit_all` end to end, stayed green — the filter did not
  swallow the rescue.

## 4. Media and Git LFS

`git lfs version` on this host answers `git-lfs/3.8.0 (GitHub; darwin arm64; go 1.27.0)`, so this is
a live path rather than a branch that never runs. The setup is limited to what Git reads:

- `git lfs install --local` — the repository's config, never the reader's global one;
- one managed block in `.gitattributes` (`# InkVault: media through Git LFS` + `filter=lfs diff=lfs
  merge=lfs -text` for the four vault image kinds and the usual media/PDF extensions), appended, never
  replacing what the reader wrote, and never duplicated thanks to the marker;
- it runs only when a media commit is actually about to happen, and only when LFS answers. No LFS →
  the same commit against ordinary blobs, which is the smaller promise and the one that cannot break
  a clone;
- the mapping is staged in the same commit as the first media it routes, so one commit explains
  itself.

Measured on the test repository: `git show HEAD:media/pic.png` returns a blob starting with
`version https://git-lfs`, and a second tick rewrites nothing.

## Check log

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | green |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | green |
| `cargo test --workspace --locked` | **1020 passed, 0 failed** (612 app — was 597, +8 parity tests +7 auto-commit/LFS/settings; 209 core — was 208, +1 settings default; 38 display-map golden — was 35, +3; the rest) |
| `bash scripts/source-audit.sh` | **898 PASS / 14 FAIL** — +8 guards over the iteration-84 baseline of 890, and the sorted FAIL list `diff`s empty against it |
| `cargo deny` | **not-run** — not installed on this machine |

**Guards added** (all eight proven non-vacuous by mutation, each turning exactly its own guard red):

| Guard | Mutation that must fail it |
|---|---|
| Iteration 85 a pasted emphasis writes only the style that is not already in force | `let added = style.added_over(self.resolved);` → `let added = style;` |
| Iteration 85 a bold link opens its delimiter outside the label | `self.write_emphasis_openers();` removed from the anchor arm |
| Iteration 85 a link destination escapes its parentheses | `if matches!(ch, '(' \| ')')` → `if false` |
| Iteration 85 a link opens at the innermost unmatched bracket | the balance check removed from `project_markdown_link_or_image` |
| Iteration 85 the timed auto-commit commits notes and config, media only on request | `auto_commit_keeps` → `return true` up front |
| Iteration 85 an auto-commit that stages nothing makes no commit and no notice | the `staged_changes_exist` probe removed from `commit_all` |
| Iteration 85 media in automatic commits is a settings row on both surfaces | the settings row id changed |
| Iteration 85 media in history goes through Git LFS when it is installed | `extra_paths.push(GIT_ATTRIBUTES_PATH);` removed |

One existing guard had to be **re-pinned**, not deleted: "emphasis delimiters are written only once
they have text to hug" asserted `open_emphasis("**", "**")` for each of the four tags, which is the
construct iteration 85 replaced. It now pins the whole new arm
(`"strong" | "b" => self.open_emphasis(InlineStyle::bold()),`) — a prefix pin would still pass if one
tag were rewired to a different style.

