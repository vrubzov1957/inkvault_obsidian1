# Spelling eval fixture — licensing and provenance

**Every window in this fixture comes from InkVault's own repository.** No personal note, no vault
content, no third-party corpus and no user text of any kind is included, and none may be added.

## Where the text comes from

| Source | Why it is allowed |
|---|---|
| `docs/**/*.md` | Documentation written for this project, already in the repository under its own licence. |
| `README.md`, `CHANGELOG.md` | The same. |

The subsystem's own specifications — `inkvault-spelling-autocorrect-implementation-foundation-handbook-v1.md`,
`inkvault-spelling-autocorrect-typo-feature-handbook-v1.md` and
`inkvault-spelling-autocorrect-supplement-v2.md` — are part of the corpus too. They live in
`docs/architecture/` with the project's other handbooks, so the `docs/**/*.md` walk picks them up;
they were only named individually while they sat in the repository root.

`docs/working/` and `docs/iteration_reports/` are **excluded** (`CORPUS_EXCLUDE_PREFIXES`), and that
exclusion is load-bearing rather than tidiness: a worklog and a report are written *about* these gates
and quote their numbers, so letting them into the corpus makes the fixture a fixed point that never
converges — regenerating it moves the frequency tables, which moves the numbers, which rewrites the
report, which makes the fixture stale again.

Regenerate with `python3 scripts/spelling/build_eval_fixture.py` and verify with `--check`; the
committed fixture must reproduce byte for byte.

## What must not be added

* **Personal notes.** Handbook §16.1 rule 1 and §21 forbid it. A vault note is the reader's text, not
  the project's, and putting one here would put it in the repository forever.
* **Any text under a licence this repository does not already carry.** A window is a verbatim phrase,
  so a quoted passage from a book or an article would import that work's licence terms into
  `fixtures/`.
* **Text from another project's documentation or source**, for the same reason.
* **A phrase containing a real person's name, an address, a token or a credential.**

## Derived files

`freq-ru.tsv` and `freq-en.tsv` are word lists with counts derived from the same corpus. They are a
frequency table, not text: no sentence, and no sequence longer than a single word, survives into
them. They are frozen on purpose — handbook §16.4 makes the gate deterministic by pinning them, so
changing one is a deliberate act that needs a new calibration report (§16.6).

## Regenerating

```text
python3 scripts/spelling/build_eval_fixture.py
```

The script is dev-only. Nothing in the running program reads the fixture, the frequency tables or the
script; they are test and measurement inputs and are never packaged into a release.
