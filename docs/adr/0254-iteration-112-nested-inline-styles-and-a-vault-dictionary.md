# ADR-0254: nested inline styles, and a spelling dictionary that belongs to a vault

- Status: accepted
- Date: 2026-11-13
- Iteration: 112
- Supersedes: none
- Related: ADR-0252 (a picture is one object), ADR-0221 (settings and iteration metadata)

## Context

Two iteration-112 brief items force representation choices rather than feature flags.

**Nested emphasis.** `project_inline` is a per-line scanner; `project_delimited` emitted the whole
body as one `VisualRun` with one `TextStyleId`. `**bold *italic***` therefore painted `*italic`
inside bold and left the last `*` visible. A run also cannot carry two weights at once, because
`TextStyleId` is a single enum value that the renderer maps to one colour/weight/italic triple.

**Vault spelling.** The user-wide dictionary lives in the configuration folder and is shared by
every vault. The brief asks for a per-vault list that travels with the notes and is used *in
addition* to the user-wide one, with its own on/off switch, and that must stay fast while typing.

## Decision

### Emphasis

1. Delimited bodies are projected **recursively**, with the enclosing style as the inner default,
   so inner constructs consume their own markers. Code spans are exempt and stay flat: their bytes
   are literal (`$…$` and `**…**` inside backticks are not math or bold).
2. A closing `***` run is split: if the body already holds an odd number of stars, the outer `**`
   takes the run's **last** two and the first closes the inner emphasis (`**… *title***`).
   Otherwise the first two close the outer run and the third is literal (`**a***` → strong `a` + `*`),
   matching CommonMark.
3. `TextStyleId` gains `StrongEmphasis`. Nesting strong and emphasis yields it; the renderer maps it
   to bold + italic in the strong colour, and the minimap treats it as accent ink. No formatting
   bitmask was introduced: one extra variant is less machinery than a parallel style algebra, and
   the only combination Markdown produces here is bold+italic.

### Vault dictionary

1. The list is `<vault>/.inkvault/spelling.txt`, one word per line, written atomically. It is plain
   text, not JSON: it is edited by hand as often as by the app, and it must not grow the vault JSON
   that every metadata write rewrites.
2. The switch is global app settings (`vault_spelling_dictionary`, default off), not vault metadata:
   it says whether *this reader* wants vault lists at all, and the brief places it in the main JSON.
3. The worker merges the two lists **once per batch that changes either file**, then reuses the
   merged dictionary for every proposal in that batch. With the switch off the vault file is not
   read at all. `ReplaceVaultDictionary(None)` is sent on a switch/close so words from the previous
   vault cannot linger.
4. "Add to dictionary" writes to the vault file when the switch is on; the user-wide list remains
   the fallback and is never silently modified in that mode.

## Consequences

- Nested bold+italic renders correctly and hidden markers map back to source bytes; the recursive
  projection is bounded by the delimited body and cannot loop (empty bodies are rejected).
- `StrongEmphasis` is a new public enum value; every exhaustive match over `TextStyleId` must handle
  it. The compiler found the two app sites; future ones will be found the same way.
- Multi-line emphasis is still unsupported: recursion happens per line, and a delimiter that closes
  on the next line is not seen. That is item 6, deliberately left out of this ADR's scope.
- A vault's words travel with the vault; the cost is one small file per vault and one merge per
  dictionary change, not per keystroke.
