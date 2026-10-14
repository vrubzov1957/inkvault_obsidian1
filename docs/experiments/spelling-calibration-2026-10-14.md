# InkVault — spelling & autocorrect: calibration report

**Date:** 2026-10-14
**Iteration:** 72
**Fixture:** `fixtures/spelling-eval/` — 500 windows, 2 languages, 4 classes, `dev`/`holdout`
**Engine:** `spellbook 0.4.2`, dictionaries pinned at `LibreOffice/dictionaries@67032ee…`
**Command:** `cargo run -p inkvault-core --example spelling_eval -- --sweep`

> **Regenerated 2026-10-14, after the fixture's corpus changed.** The three spelling handbooks moved
> from the repository root into `docs/architecture/` (so they joined the `docs/**` corpus), and
> `docs/working/` and `docs/iteration_reports/` were excluded from it. Both change the frequency
> tables, so every number below is the second set this fixture has produced. The tables in §1 are the
> current ones; the reasoning in §2 is unchanged and the shipped threshold is still 750.

---

## 1. What was measured

The sweep runs the shipped engine at every threshold from 650 to 900 in steps of 25, on `dev` and on
`holdout`, and reports the four gated quantities of handbook §16.3: the false-positive rate on
`clean`, precision on `typo1`, recall on `typo1`, and precision on `layout`. Frequencies come from the
frozen `freq-*.tsv` tables beside the windows, never from a live index, so the numbers are
reproducible on a machine that has never opened a vault.

### dev

| T | clean FP | precision (typo1) | recall (typo1) | precision (layout) |
|---|---|---|---|---|
| 650 | 0.00 % | 100.0 % | 32.1 % | 89.5 % |
| 675 | 0.00 % | 100.0 % | 29.9 % | 89.5 % |
| 700 | 0.00 % | 100.0 % | 26.3 % | 89.5 % |
| 725 | 0.00 % | 100.0 % | 26.3 % | 100.0 % |
| **750** | **0.00 %** | **100.0 %** | **26.3 %** | **100.0 %** |
| 775 | 0.00 % | 100.0 % | 22.6 % | 100.0 % |
| 800 | 0.00 % | 100.0 % | 20.4 % | 100.0 % |
| 825 | 0.00 % | 100.0 % | 19.0 % | 100.0 % |
| 850 | 0.00 % | 100.0 % | 18.2 % | 100.0 % |
| 875 | 0.00 % | 100.0 % | 17.5 % | 100.0 % |
| 900 | 0.00 % | 100.0 % | 14.6 % | 100.0 % |

### holdout

| T | clean FP | precision (typo1) | recall (typo1) | precision (layout) |
|---|---|---|---|---|
| 650 | 0.00 % | 95.2 % | 31.7 % | 100.0 % |
| 675 | 0.00 % | 95.2 % | 31.7 % | 100.0 % |
| 700 | 0.00 % | 100.0 % | 30.2 % | 100.0 % |
| 725 | 0.00 % | 100.0 % | 30.2 % | 100.0 % |
| **750** | **0.00 %** | **100.0 %** | **30.2 %** | **100.0 %** |
| 775 | 0.00 % | 100.0 % | 25.4 % | 100.0 % |
| 800 | 0.00 % | 100.0 % | 22.2 % | 100.0 % |
| 825 | 0.00 % | 100.0 % | 19.0 % | 100.0 % |
| 850 | 0.00 % | 100.0 % | 15.9 % | 100.0 % |
| 875 | 0.00 % | 100.0 % | 11.1 % | 100.0 % |
| 900 | 0.00 % | 100.0 % | 9.5 % | 100.0 % |

---

## 2. The shipped threshold, and why the sweep does not move it

Handbook §16.5 step 3 says to pick the **smallest** threshold that passes G1, G2 (with a margin),
G3 and G4 on `dev`. Read off the table alone, that is 650. The shipped constant stays at **750**, and
this section is the reason, stated so that the next person to read the sweep does not have to
rediscover it.

**1. Three of the four columns carry no information on `dev`.** `clean FP` is 0.00 % at *every*
threshold, and `typo1` precision is 100.0 % at *every* threshold on `dev` — on `holdout` precision
does move, 95.2 % at 650–675 against 100.0 % from 700, but that is a difference the gate cannot act
on, because 95.2 % still clears its 75 % floor. The engine's selectivity does not come from the
threshold on this data set — it comes from `AMBIGUITY_LIMIT` (a token with more than two
dictionary-accepted candidates is never judged) and from `SOURCE_VAULT_DF_EXCLUDE`. So the "smallest
passing T" would be chosen by the recall column alone, which is exactly the failure mode the
protocol's ordering exists to prevent: a threshold picked for recall is a threshold picked to be
permissive, and the clean column that is supposed to stop it cannot.

**2. Below 701 the choice is not available at all.** `policy.rs` holds
`const _: () = assert!(AUTOCORRECT_CONFIDENCE_MIN_PERMILLE as u32 > WEIGHT_UNIQUE + WEIGHT_EDIT);`
— decision D6, "without vault evidence the best possible score is 450 + 250 = 700, so a threshold
above 700 makes *no evidence, no suggestion* a property of the formula rather than of a runtime
branch". At 650 or 675 that invariant is false: a single dictionary-accepted candidate one edit away
from a word the vault has never seen would be offered, which is the behaviour S6 forbids. So the
protocol's range and the constitution's invariant disagree, and the constitution wins: the real
candidate set is 701–900, not 650–900.

**3. 700 is legal but has no margin.** At 700 the invariant holds by exactly zero permille, so any
later weight change that raises `WEIGHT_UNIQUE + WEIGHT_EDIT` by one point would break it silently in
a release build. 750 keeps a 50-permille margin, which is what makes D6 robust rather than merely
true today.

**4. 750 passes every gate on both splits, with room.** G1 0.00 % ≤ 1.0 %; G2 100.0 % ≥ 80 % (dev)
and ≥ 75 % (holdout); G3 26.3 % ≥ 25 % (dev); G4 100.0 % ≥ 80 %. Nothing in §16.5's step 6 fallback
is triggered, so there is no pressure to move.

**Consequence, recorded honestly:** recall on `typo1` is **26.3 % on dev** against a gate floor of
25 %. The gate is met, but only just, and the reason is not the threshold — it is that most of the
fixture's single-edit typos produce more than two dictionary-accepted candidates, at which point the
engine deliberately says nothing. Raising recall means revisiting `AMBIGUITY_LIMIT` and the weights
by the same protocol (§16.6), not lowering the threshold.

---

## 3. What the fixture does not establish

Recorded so the next calibration does not over-read these numbers.

* **The `clean` class does not discriminate.** Nothing was offered on any of the 200 `clean` windows
  at any threshold from 650 to 900. G1 is therefore satisfied trivially, and the 0.00 % figure is
  evidence of the engine's conservatism rather than of the threshold's quality. A future fixture
  should include clean windows built from the *near misses* — real words that are one edit away from
  a common misspelling — or G1 will keep passing for free.
* **The double-annotation rule (§16.1 rule 2) was not honoured.** Every window was labelled by one
  pass in one sitting; the rule asks for two passes at least 48 hours apart, or a second annotator.
  The windows are machine-generated from the repository's own text, so the label is derived rather
  than judged, and the risk is narrower than for hand-labelled data — but it is not the rule as
  written, and it is listed as an open item rather than a satisfied one.
* **`typo2` is reported and not gated** (G6). The engine offers something on 2 of the 60 two-edit
  windows, and neither is right. That is the designed behaviour — a two-edit typo usually has too
  many one-edit candidates to resolve — and the number is here so nobody reads the silence as a bug.
* **The layout class is small** (20 windows per language, 28 on `dev`). A precision of 100 % on 17
  changes is a weak estimate; the holdout column agrees, but the sample cannot separate thresholds.
* **One annotator, one machine.** No inter-annotator agreement figure exists, and no measurement was
  repeated on a second machine.

---

## 4. Reproducing this report

```text
python3 scripts/spelling/build_eval_fixture.py --check   # the fixture is the committed one
cargo run -p inkvault-core --example spelling_eval -- --sweep
cargo test -p inkvault-core --test spelling_eval_gate
```

The gate test runs in `cargo test --workspace` (handbook §16.4), so a weight change that breaks any
of G1–G4 is red in CI without anybody running the sweep.
