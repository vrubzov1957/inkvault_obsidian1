# InkVault spelling evaluation fixture

The labelled baseline for the spelling & autocorrect engine (handbook §16.1), introduced in
Iteration 72. `windows.jsonl` holds 500 windows; `freq-ru.tsv` and `freq-en.tsv` hold the frozen
document frequencies the eval runs against.

## Files

| File | Contents |
|---|---|
| `windows.jsonl` | One JSON object per window: `id`, `lang`, `class`, `source`, `split`, `context`, `expected`, `note`. |
| `freq-ru.tsv` | `term<TAB>document frequency` for Russian, frozen. |
| `freq-en.tsv` | The same for English. |
| `README-licensing.md` | Where the text comes from and what may be added to it. |

## Composition

| Class | ru | en | What it measures |
|---|---|---|---|
| `typo1` | 100 | 100 | one deleted letter — recall and precision (gates G2, G3) |
| `typo2` | 30 | 30 | two deleted letters — reported, not gated (G6) |
| `layout` | 20 | 20 | typed on the other keyboard layout (G4) |
| `clean` | 100 | 100 | no error — false positives (G1) |

`dev` is two thirds and `holdout` one third, decided by a hash of the window id so the split is
stable and stratified by class and language. The threshold is chosen on `dev` only (handbook §16.5).

## How it is built

`scripts/spelling/build_eval_fixture.py` reads this repository's own Markdown — `docs/**/*.md`, the
root `README.md` and `CHANGELOG.md`, and the three spelling handbooks — takes short same-script
phrases of ordinary words, and applies one deterministic mutation per class. It is dev-only: nothing
in the running program reads it, and the frequency tables it writes are frozen so the eval never
depends on a live index (handbook §16.4, risk R-b).

```text
python3 scripts/spelling/build_eval_fixture.py          # regenerate
python3 scripts/spelling/build_eval_fixture.py --check  # prove the committed fixture is current
```

A window is a phrase of at most 256 bytes ending in the target word followed by a space, which is the
shape the engine is actually asked about: the window rule reads back from a boundary character, at
most five tokens of one script. Every filler word is a corpus word used in at least two files, so the
engine has vault evidence for it and no unrelated out-of-vocabulary word sits in the same window.

A mutation that happens to spell a real corpus word is dropped rather than counted as a miss: the
engine cannot be expected to flag a word that is spelled correctly.

## Reading the numbers

`docs/experiments/spelling-calibration-2026-10-14.md` holds the sweep and the choice of threshold, and —
importantly — what this fixture does **not** establish. In short: the `clean` class never fires at any
threshold, so G1 passes for free, and the double-annotation rule of handbook §16.1 was not honoured.
Both are open items, not satisfied ones.
