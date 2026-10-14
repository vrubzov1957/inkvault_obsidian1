#!/usr/bin/env python3
"""Build the spelling evaluation fixture (handbook §16.1).

Writes, under `fixtures/spelling-eval/`:

  * `windows.jsonl`  — the labelled windows, one JSON object per line;
  * `freq-ru.tsv`    — the frozen Russian document frequencies;
  * `freq-en.tsv`    — the frozen English document frequencies.

Dev-only. Nothing in the running program reads this script, and the frequency tables it writes are
frozen on purpose: `spelling_eval_gate` reads them instead of a live index so the gate is
deterministic and green on a machine with no vault (handbook §16.4, risk R-b).

Provenance rule (handbook §16.1 rule 1): every phrase comes from **this repository's own text**.
No personal notes are read, and the corpus list below is explicit rather than a directory walk that
could pick something up by accident.

Usage:
    python3 scripts/spelling/build_eval_fixture.py [--check]

`--check` regenerates into memory and compares with what is on disk, so CI can prove the committed
fixture is the one this script produces.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "spelling-eval"

# The corpus, by name. `docs/` is walked because it is a documentation tree this project owns; the
# two root files are named individually because a root walk would pick up build output.
CORPUS_GLOBS = ["docs/**/*.md"]
CORPUS_FILES = ["README.md", "CHANGELOG.md"]
# Per-iteration output, kept out of the corpus on purpose. A worklog and an iteration report are
# written *about* a gate and quote its numbers, so letting them into the corpus makes the fixture a
# fixed point that never converges: regenerating it changes the frequency tables, which changes the
# numbers, which changes the report, which makes the fixture stale again. Everything else in `docs/`
# is a document the project keeps — ADRs, architecture handbooks, release notes — and belongs.
CORPUS_EXCLUDE_PREFIXES = ("docs/working/", "docs/iteration_reports/")

EN_WORD = re.compile(r"[A-Za-z]{3,32}")
RU_WORD = re.compile(r"[А-Яа-яЁё]{3,32}")

EN_KEYS = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`"
RU_KEYS = "йцукенгшщзхъфывапролджэячсмитьбюё"

# How many windows of each class and language to emit (handbook §16.1).
PLAN = {
    ("ru", "typo1"): 100,
    ("en", "typo1"): 100,
    ("ru", "typo2"): 30,
    ("en", "typo2"): 30,
    ("ru", "layout"): 20,
    ("en", "layout"): 20,
    ("ru", "clean"): 100,
    ("en", "clean"): 100,
}

# A phrase is at most this long in bytes, matching the engine's own window budget so a fixture
# window is something the engine could actually have been asked about.
MAX_CONTEXT_BYTES = 256


def _relative(path: Path) -> str:
    """`path` as a slash-separated path relative to the repository root."""
    return path.relative_to(ROOT).as_posix()


def corpus_documents() -> list[tuple[str, str]]:
    """Every corpus file as `(relative path, text)`."""
    paths: list[Path] = []
    for pattern in CORPUS_GLOBS:
        paths.extend(sorted(ROOT.glob(pattern)))
    for name in CORPUS_FILES:
        candidate = ROOT / name
        if candidate.is_file():
            paths.append(candidate)
    paths = [
        path
        for path in paths
        if not any(
            _relative(path).startswith(prefix) for prefix in CORPUS_EXCLUDE_PREFIXES
        )
    ]
    documents = []
    for path in paths:
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        documents.append((str(path.relative_to(ROOT)), text))
    if not documents:
        raise SystemExit("no corpus found; run this from a checkout of the repository")
    return documents


def document_frequencies(documents: list[tuple[str, str]]) -> dict[str, dict[str, int]]:
    """Per language, how many corpus files contain each word."""
    counts: dict[str, dict[str, int]] = {"ru": defaultdict(int), "en": defaultdict(int)}
    for _, text in documents:
        for lang, pattern in (("ru", RU_WORD), ("en", EN_WORD)):
            for word in {match.group(0).lower() for match in pattern.finditer(text)}:
                counts[lang][word] += 1
    return {lang: dict(table) for lang, table in counts.items()}


def map_layout(word: str) -> str:
    """Type `word` on the other layout: the physical key pairing of `spelling::layout`."""
    if all(ch.isascii() and ch.isalpha() for ch in word):
        source, target = EN_KEYS, RU_KEYS
    elif all("а" <= ch.lower() <= "я" or ch.lower() == "ё" for ch in word):
        source, target = RU_KEYS, EN_KEYS
    else:
        return word
    out = []
    for ch in word:
        lower = ch.lower()
        index = source.find(lower)
        if index < 0:
            out.append(ch)
            continue
        mapped = target[index]
        out.append(mapped.upper() if ch.isupper() else mapped)
    return "".join(out)


def delete_letters(word: str, count: int, seed: int) -> str | None:
    """Delete `count` interior letters, deterministically."""
    if len(word) - count < 3:
        return None
    positions = list(range(1, len(word)))
    chosen: list[int] = []
    state = seed
    for _ in range(count):
        if not positions:
            return None
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        chosen.append(positions.pop(state % len(positions)))
    return "".join(ch for index, ch in enumerate(word) if index not in chosen)


def phrases(documents: list[tuple[str, str]], lang: str, frequencies: dict[str, int]):
    """Every usable `(context, target, correct)` phrase in the corpus, in a stable order.

    A phrase is a run of same-script words ending in the target, at most five words long, all of
    them ordinary words the corpus uses more than once — so the engine has vault evidence for the
    correction and no unrelated out-of-vocabulary word in the same window to muddy the measurement.
    """
    pattern = RU_WORD if lang == "ru" else EN_WORD
    for _, text in documents:
        for line in text.splitlines():
            if len(line) > 400:
                continue
            words = [match.group(0) for match in pattern.finditer(line)]
            if len(words) < 2:
                continue
            for index in range(1, len(words)):
                target = words[index]
                if frequencies.get(target.lower(), 0) < 3:
                    continue
                fillers = words[max(0, index - 3) : index]
                if not all(frequencies.get(word.lower(), 0) >= 2 for word in fillers):
                    continue
                context = " ".join([*fillers, target]) + " "
                if len(context.encode()) > MAX_CONTEXT_BYTES:
                    continue
                yield context, target


def build() -> tuple[str, dict[str, str]]:
    documents = corpus_documents()
    frequencies = document_frequencies(documents)
    records: list[dict[str, str]] = []
    for (lang, klass), wanted in PLAN.items():
        table = frequencies[lang]
        produced = 0
        seen: set[str] = set()
        for seed, (context, target) in enumerate(phrases(documents, lang, table)):
            if produced >= wanted:
                break
            if context in seen:
                continue
            if klass == "clean":
                mutated = target
                note = "no error"
            elif klass == "typo1":
                mutated = delete_letters(target, 1, seed)
                note = "one deleted letter"
            elif klass == "typo2":
                mutated = delete_letters(target, 2, seed)
                note = "two deleted letters"
            else:
                mutated = map_layout(target)
                note = "typed on the other layout"
            if mutated is None or len(mutated) < 3:
                continue
            # A mutation that changed nothing is not a mutation; a `clean` window is the one class
            # where "unchanged" is the point.
            if klass != "clean" and mutated == target:
                continue
            # A mutation that happens to be a real corpus word is not a typo the engine can be
            # expected to flag, so it is dropped rather than counted as a miss.
            if klass != "clean" and table.get(mutated.lower(), 0) > 0:
                continue
            seen.add(context)
            identifier = f"{lang}-{klass}-{produced:03d}"
            # Two thirds dev, one third holdout, decided by a hash of the id so the split is stable
            # and independent of how many windows happen to be produced.
            digest = int(hashlib.blake2b(identifier.encode(), digest_size=4).hexdigest(), 16)
            records.append(
                {
                    "id": identifier,
                    "lang": lang,
                    "class": klass,
                    "source": "repo",
                    "split": "holdout" if digest % 3 == 0 else "dev",
                    "context": context.replace(target, mutated, 1),
                    "expected": context,
                    "note": note,
                }
            )
            produced += 1
        if produced < wanted:
            raise SystemExit(
                f"only {produced} of {wanted} {lang}/{klass} windows could be built; "
                "the corpus is too small for the planned fixture"
            )
    lines = "\n".join(json.dumps(record, ensure_ascii=False, sort_keys=True) for record in records)
    tables = {
        lang: "\n".join(
            f"{word}\t{count}" for word, count in sorted(table.items()) if count >= 1
        )
        for lang, table in frequencies.items()
    }
    return lines, tables


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="compare with the committed fixture instead of writing it",
    )
    arguments = parser.parse_args()
    lines, tables = build()

    if arguments.check:
        failures = []
        committed = (OUT / "windows.jsonl").read_text(encoding="utf-8")
        if committed.rstrip("\n") != lines:
            failures.append("windows.jsonl")
        for lang, text in tables.items():
            if (OUT / f"freq-{lang}.tsv").read_text(encoding="utf-8").rstrip("\n") != text:
                failures.append(f"freq-{lang}.tsv")
        if failures:
            print(f"the committed fixture is stale: {', '.join(failures)}", file=sys.stderr)
            return 1
        print("fixture is up to date")
        return 0

    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "windows.jsonl").write_text(lines + "\n", encoding="utf-8")
    for lang, text in tables.items():
        (OUT / f"freq-{lang}.tsv").write_text(text + "\n", encoding="utf-8")
    total = len(lines.splitlines())
    print(f"wrote {total} windows and 2 frequency tables to {OUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
