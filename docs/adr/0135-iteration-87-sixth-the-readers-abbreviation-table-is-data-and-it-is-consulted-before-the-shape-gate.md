# ADR-0135: Iteration 87 sixth — the reader's abbreviation table is data, and it is consulted before the shape gate

- Status: Accepted
- Date: 2026-10-20

## Context

The reader: Simplenote expands `тп` → `т.п.`, while InkVault offers `топ` / `типа` or ignores the
token altogether.

Where Simplenote's expansion really comes from: its source has no autocorrect table anywhere — the
expansion is **macOS's own text replacement**, platform data. InkVault runs its own engine (handbook
rule S2), so it has no such table at all; and it cannot grow one by tuning, because `тп` is two
letters and `TOKEN_MIN_CHARS` is 3 — the candidate engine never sees the token, so no edit-distance
threshold can make `т.п.` win. The engine's own rule is that data a reader may want to change does
not live in Rust source (`core/src/spelling/case.rs`).

## Decision

**Abbreviations are a data file, seeded once, consulted by the proposal engine before the shape
gate.**

- **The file is the reader's.** `config_dir()/spelling-abbreviations.tsv`, seeded on first run with
  the measured Russian set (`тп→т.п.`, `тд→т.д.`, `тк→т.к.`, `др`, `ул`, `рис`, `стр`, `см`,
  `напр`). Keys are validated (2–8 letters of one script, lowercased); malformed lines and comments
  are skipped; the loader keeps the last good table when a rewrite lands half-written.
- **The table is consulted before the shape gate** — the candidate engine's minimum length — because
  a two-letter token never reaches the typo path. Waiting for the ordinary engine would wait forever;
  the table *is* the engine for these tokens.
- **A claimed word outranks the table.** The user dictionary is checked first: a reader who has
  claimed an abbreviation-looking word is never overruled by the seed.
- **The expansion keeps the written form and applies whatever the token's case**: `Тп` expands to
  `т.п.`, not to `Т.п.` — the reader capitalised an abbreviation, not a sentence, so the
  sentence-capitalisation rule is deliberately not stacked on top.
- **The score is `ABBREVIATION_SCORE_PERMILLE`** (980), above the typo threshold: an exact table hit
  outranks every edit-distance neighbour by construction.
- **The loader's stamp is a three-state enum** (`Unseen` / `Missing` / `Present`). An `Option`
  conflates "never looked" with "file missing", and on a fresh install that conflation meant the seed
  was never written at all — the loader's own test caught it before it shipped.
