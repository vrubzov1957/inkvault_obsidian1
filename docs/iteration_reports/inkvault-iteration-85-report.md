# Iteration 85 report — a paste that matches Obsidian, a bracket that stays inside its link, and a timer that asks

**Date:** 2026-10-20
**Baseline:** `f106151` (iteration 84 audit stripes), clean tree.
**Scope:** two reader reports about Markdown correctness, both narrowed by evidence rather than
guesswork: the same rich clipboard converted by three programs, and one citation line that displays
half-coloured. A third request arrived mid-iteration and is part of the same record: the timed
auto-commit wrote commits that contained no note, so its scope became a settings decision — notes and
the vault config by default, media on request, through Git LFS.

---

## Headline

| Item | Before | After |
|---|---|---|
| Pasting the reader's payload | 3 differences from Obsidian | `diff` **empty** — byte-identical |
| Bold from `<strong><span style="font-weight:700">` | `****bold****` | `**bold**` |
| A bold link | `[******label](url)******` (not valid Markdown) | `**[label](url)**` |
| A destination with parentheses | `…/Godot_(game_engine)` — truncated link | `…/Godot_\(game_engine\)` |
| Code block from the payload | correct already | unchanged, pinned by a test |
| `[[1](url)]` | `[1` painted as the link, `]` outside | `1` painted, both brackets text |
| A timed commit from bookkeeping alone | `.inkvault/vault.json` / `.DS_Store` alone, 15 times in the reader's vault | no commit; notes, config and trash still travel |
| A status row that stages nothing | `There are no staged changes to commit` | silent tick |
| Media in the history | always, as ordinary blobs | on request only, through Git LFS |

**Gates:** `cargo fmt --check` green; `cargo clippy --workspace --all-targets --all-features --locked
-- -D warnings` green; `cargo test --workspace --locked` green — **1020 passed, 0 failed** (612 app,
209 core, 38 display-map golden); `bash scripts/source-audit.sh` — **898 PASS / 14 FAIL**, eight new
guards, FAIL set `diff`-identical to the iteration-84 baseline. `cargo deny` is not installed here →
**not-run**, not passing.

---

## 1. The paste: what was actually wrong

The reader supplied `ins-obsidian.md`, `ins-ink.md` and `ins-sublime.md` — the same clipboard from
Obsidian, from InkVault and from bare Sublime Text — and the clipboard itself was still on the
pasteboard, so the exact 62 480-byte HTML payload was captured rather than reconstructed
(`tmp/clip-iteration85.html`). That turned a vague "Obsidian is smarter" into a diff.

`diff -u ins-obsidian.md ins-ink.md` had **three** hunks, not the general mess the report suggested:
bold doubled, bold links mangled, and one URL not escaped. Lists, rules, tables, blockquotes, the
fenced code block and its internal padding, and the `[[1](url), [2](url)]` citation lists were
already identical. In particular **the code block needed nothing** — the assignment's worry that code
loses or gains indentation was already solved by the preserved-whitespace work of iteration 79.

The cause of the doubling is visible in the payload: Google Docs writes

```html
<strong><span style="font-family: Arial; font-weight: 700">Да, вы абсолютно…</span></strong>
```

and the converter opened one delimiter per *element*. Two sources, two `**`. Three sources around one
anchor gave six, and because the anchor's `[` was written eagerly while the openers were deferred, the
delimiters landed inside the label and closed after the destination — which is not valid Markdown at
all, so the bold was lost as well as the text being ugly.

## 2. The paste: what changed

An emphasis element now writes **only the part of its style that is not already in force**
(ADR-0120). The resolved style lives on the converter, each frame remembers the style from before it
opened, and an element that adds nothing pushes a frame that writes no delimiter — the frame is still
needed so open and close stay paired for its ancestors. `==` joined the model, because
`<mark><strong>` is a real nesting; inline code stayed a literal marker.

The anchor arm now places the held-back space and flushes pending openers **before** the bracket,
which is what moves the delimiter outside the label and keeps `one / **[B](url)**` from becoming
`one /** [B](url)**`.

Destinations escape `(` and `)`. That is not cosmetic: `[x](…/Godot_(game_engine))` ends at the first
`)`, so the link points at a truncated URL and the remainder becomes text.

Eight tests (`rich_clipboard::obsidian_parity_tests`) pin one shape each, including the two
"do not over-fix" cases: emphasis that opens *inside* a label must stay inside it, and a `<pre>`
block must keep its padding and its line count.

## 3. The bracket

The reader's `[[1](url)]` displayed as `[1]` with the closing bracket in body colour. The visible
text was right; the styling was not. `project_markdown_link_or_image` — a hand-written scanner that
runs per visible line for speed — took the **first** `[` as the link opener, so the link style
covered `[1` and the final `]` fell outside.

CommonMark opens a link at the innermost unmatched bracket, and the grammar this workspace already
depends on agrees; a `tree-sitter-md` dump over the same text shows `"["` as a text node, then
`inline_link 1..25` with `link_text 2..3`, then `"]"` as text. The display map was the only component
that disagreed.

`label_brackets_are_balanced` now disqualifies an opener whose label leaves a `[` unclosed, and the
scan advances one byte to find the right bracket (ADR-0121). The rule is a property of the label, not
of the neighbouring character, so `[a [b] c](url)` keeps working.

Because the visible text does not change, the regression test asserts the **runs**: the link-styled
run must spell exactly the label, and the leading bracket must be `Body`. A test on `visible_text()`
alone would have passed before the fix.

## 4. Guards

| Guard | New / re-pinned | Probe (mutation → guard FAIL) |
|---|---|---|
| a pasted emphasis writes only the style that is not already in force | new | `added_over` call replaced by the raw style |
| a bold link opens its delimiter outside the label | new | the `write_emphasis_openers()` call removed from the anchor arm |
| a link destination escapes its parentheses | new | the `matches!(ch, '(' \| ')')` test replaced by `false` |
| a link opens at the innermost unmatched bracket | new | the balance check removed from the scanner |
| the timed auto-commit commits notes and config, media only on request | new | `auto_commit_keeps` returning `true` up front |
| an auto-commit that stages nothing makes no commit and no notice | new | the `staged_changes_exist` probe removed |
| media in automatic commits is a settings row on both surfaces | new | the settings row id changed |
| media in history goes through Git LFS when it is installed | new | the `.gitattributes` staging removed |
| emphasis delimiters are written only once they have text to hug | re-pinned | — (asserted the old `open_emphasis("**", "**")` arms) |

The re-pin is the only existing guard this iteration touched, and it was re-pinned to the **whole new
arm** rather than to a prefix: `"strong" | "b" => self.open_emphasis(InlineStyle::bold()),` — a prefix
pin would still pass if one tag were rewired to a different style, which is the vacuity trap two
iterations in a row have already caught.

## 5. Tests added

| Test | What it pins |
|---|---|
| `a_restated_bold_writes_one_delimiter` | `****` → `**` for the Google Docs shape |
| `a_restated_style_between_two_runs_collapses_instead_of_nesting` | a redundant span between two runs |
| `a_bold_link_opens_its_delimiter_before_the_bracket` | the delimiter lands outside the label |
| `a_space_before_a_bold_link_stays_outside_the_delimiter` | the held-back space is placed first |
| `emphasis_inside_a_link_label_stays_inside_it` | the fix must not push every emphasis out |
| `parentheses_in_a_link_destination_are_escaped` | `Godot_\(game_engine\)` |
| `parentheses_in_an_image_destination_are_escaped_too` | the image path shares the escaper |
| `a_pre_block_keeps_its_padding_and_its_line_count` | code keeps its indentation and gains no line |
| `a_link_inside_literal_brackets_paints_only_its_label` | the reported `[1]` styling |
| `two_links_inside_one_literal_bracket_pair_paint_both_labels_only` | the `[[1](url), [2](url)]` shape |
| `a_balanced_bracket_inside_link_text_is_still_a_link` | the over-fix guard |
| `auto_commit_never_records_the_finders_own_files` | a `.DS_Store`-only tick writes nothing |
| `auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick` | config is content; an idle tick is silent |
| `auto_commit_leaves_media_alone_until_the_reader_asks_for_it` | media waits for the scope |
| `auto_commit_still_commits_a_copy_that_lives_in_the_trash` | the rescue survives the filter, picture included |
| `media_lfs_is_configured_once_and_only_when_git_lfs_answers` | one marker, one pointer blob |
| `media_scope_configures_lfs_only_when_the_commit_holds_media` | LFS is about media, not every attachment |
| `git_auto_commit_media_is_off_by_default_and_absent_from_an_older_file` | the preference defaults off, no migration |
| `staged_changes_exist_answers_false_when_the_index_matches_head` | the probe's two answers |

## 6. The auto-commit stops committing paths that did not change — and asks before it commits media

The reader's third report of the iteration was about the vault rather than the converter: the timed
auto-commit produces commits for files that did not change. Their vault
(`/Users/user/Desktop/1212`) proved it precisely — fifteen commits whose entire content is
bookkeeping:

```
a24033a InkVault automatic commit   -  -  .inkvault/.DS_Store
2364f70 InkVault automatic commit   4  4  .inkvault/vault.json
61a289e InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: true -> false)
ee5bbd4 InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: false -> true)
…
461634e InkVault staged changes   186  0  .inkvault/vault.json
```

Two different faults were behind that, and they needed different answers (ADR-0122):

1. **The snapshot was unfiltered.** `commit_all` staged **every** row of the status snapshot, and the
   snapshot contains the app's own state because it is a path like any other. `.DS_Store` arrived the
   same way: the vault scanner already refuses to list it as a file, Git does not refuse to track it.
2. **A status row is not a change.** `git status` reports what *may* differ; the index is the authority
   on what does. A file rewritten byte for byte left the index equal to `HEAD`, and the old path
   turned that into `Git exited with status 1: There are no staged changes to commit` — an error the
   reader did nothing to earn.

The reader also settled the scope, which the timer had no business choosing alone: **notes and the
vault's own config are what history is for, media is their call, and the trash is always content.**

The policy, as shipped:

| Path | Default | With "Media in automatic commits" |
|---|---|---|
| `*.md` notes | committed | committed |
| `.inkvault/vault.json` (vault config) | committed | committed |
| `.inkvault/trash/**` (rescued copies, any extension) | committed | committed |
| pictures, PDFs, audio, video, other files | left in the panel | committed |
| `.DS_Store`, `Thumbs.db`, `desktop.ini` | never | never |

`auto_commit_keeps` answers in that order — junk first, then the always-committed paths, then the
scope — and the scope is a typed `AutoCommitScope` filled from
`AppSettings::git_auto_commit_media` at the moment the tick fires, so a setting changed while the
timer waits applies to the tick that fires next.

After `git add`, `staged_changes_exist` asks the **index** whether it holds anything, and a tick that
staged nothing ends with no commit and **no notice**. That is the reader's "файлы, у которых точно
нет изменений", answered by the same authority Git itself uses.

The skipped rows are not hidden: they stay in the panel, where the reader can stage and commit them
by hand. The timer loses the authority to decide what history is; the reader does not.

Measured on the reader's vault: of the 15 bookkeeping-only commits, 14 are `InkVault automatic
commit` and one is `InkVault staged changes`. Under the new policy the `.DS_Store` one would not be
written at all; the `vault.json` ones still would — the reader asked for the vault's config in
history, and a sidebar toggle is a real change to it — while an idle tick now writes nothing.

## 7. Media in history, and Git LFS

Turning media on would be a poor trade if it meant megabytes per commit, so the media scope is paired
with LFS (ADR-0123). The setup is deliberately small, and limited to what Git itself reads:

- `git lfs install --local` — the **repository's** config, never the reader's global one;
- a managed block in `.gitattributes`, starting with `# InkVault: media through Git LFS`, covering
  `png jpg jpeg webp gif bmp tiff tif svg mp3 m4a wav mp4 mov webm pdf`. The marker is the
  idempotence key, so a second media commit rewrites nothing and a `.gitattributes` the reader wrote
  for their own patterns is appended to, never replaced;
- it runs only when a media commit is actually about to happen — never for notes, never at startup,
  and never for a script or an imported settings file that the media scope also commits — and only
  when `git lfs version` answers. Without LFS the same commit happens against ordinary blobs: the
  reader asked for media in history, and the smaller promise is the one that cannot break a clone.

The mapping is staged **in the same commit as the first media it routes**, so the history that adds a
pointer also records why it is a pointer. Attributes are read from the working tree, so one commit is
enough. The notice says which happened: `Committed, media via Git LFS` or
`Committed all Git changes`.

New settings row, on both settings surfaces: **Media in automatic commits — Off/On**, directly under
the auto-commit interval. Its help text names the trade: notes and the vault file are always
committed; with it on, pictures, PDFs and other attachments join them, through Git LFS when installed.

## 8. Open items

* `cargo deny` is absent → reported **not-run**.
* The 14 audit failures are the baseline's; they are inherited and untouched.
* `ins-ink.md` in the repository root still holds the **pre-fix** output, on purpose: it is the
  evidence for this iteration, alongside `ins-obsidian.md`. The conversion is reproduced by the tests,
  so the file is documentation rather than a fixture.
* Not changed, and named because the reader asked about escaping in general: `escape_markdown_text`
  still escapes only backslashes, so literal `*`, `_`, `#` and brackets in copied prose stay literal.
  Escaping them would break the browser citation lists the payload is full of (`[1](url)` inside
  `[…]` is exactly what must *not* be escaped), and Obsidian does not escape them either.
