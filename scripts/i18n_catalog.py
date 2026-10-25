#!/usr/bin/env python3
"""Keep the locale catalogs honest.

Iteration 94, item 5. The message id is the English text, so the *source* is the English catalog and
the only files this script guards are the others: `crates/app/assets/locales/<code>.json`.

    scripts/i18n_catalog.py --check      # every invariant below; exit 1 on the first failure class
    scripts/i18n_catalog.py --report     # coverage per language, no failure

## The invariants

1. **Every catalog parses, and every value is a non-empty string.** A malformed catalog is caught here
   rather than at runtime, where it would silently degrade to English.
2. **No dead key.** Every key in a catalog must appear as a `tr("…")` message id (or a
   `tr_args("…", …)` / `tr_in(language, "…")` one) somewhere in
   `crates/app/src`. A key nothing uses is a translation that can never be displayed — the usual cause
   is a message id that was reworded, and the usual symptom without this check is a catalog that
   grows stale for a year without anyone noticing.
3. **No duplicate key.** JSON parsers keep the last duplicate silently, so a duplicate is a
   translation that vanishes. Checked on the raw text, before parsing.
4. **Every `tr` argument is a string literal.** The catalog is the set of message ids the source
   contains; a computed id (`tr(some_var)`) would be invisible to this script and to every translator,
   so it is refused.
5. **Placeholders match.** If a message id contains `{name}` slots, its translation must contain
   exactly the same names. A translation that drops a slot renders the number nowhere; one that
   invents a slot renders the literal `{name}`. Both are visible only in the right language at the
   right moment, which is exactly the kind of defect a guard is for.

`--coverage` is invariant 6 as a separate mode, because it fails in ordinary development rather than
on a broken file: **a shipped catalog must translate every message id the source draws.** A new label
added without a translation is a defect the reader sees in the wrong language, and this is what names
it the day it lands instead of a year later. A language still being written does not belong in
`assets/locales/` yet — the directory is what the binary embeds, and the fallback rule means an
absent file is safe while a half-file is a promise the audit now enforces.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE_ROOT = ROOT / "crates/app/src"
CATALOG_ROOT = ROOT / "crates/app/assets/locales"

# The three spellings of a lookup: `tr(id)`, `tr_args(id, args)` and `tr_in(language, id)`. The last
# one is the pure half a test or a ranking call uses (iteration 96, item 4), and it is the same kind of
# call site: a literal id that a translator must be able to see. The optional group skips the leading
# language argument, which is a bare identifier or a path with no comma or quote in it.
TR_LITERAL = re.compile(
    r'(?<![A-Za-z0-9_])(?:tr|tr_args|tr_in)\(\s*(?:[^",]*?,\s*)?"((?:[^"\\]|\\.)*)"',
    re.S,
)
TR_ANY = re.compile(r"(?<![A-Za-z0-9_])(?:tr|tr_args)\(\s*([^\"\s)]|$)")
# The language-taking form is checked on its *second* argument, which is the message id. Two patterns
# rather than one with an optional skip: a single pattern cannot tell "the first argument was skipped,
# so the next thing is the id" from "there was no first argument", and the ambiguous version reported
# every `tr_in(language, "…")` as a computed id.
TR_IN_ANY = re.compile(r"(?<![A-Za-z0-9_])tr_in\([^\",]*?,\s*([^\"\s)]|$)")
PLACEHOLDER = re.compile(r"\{([A-Za-z0-9_]+)\}")
KEY_LINE = re.compile(r'^\s*"((?:[^"\\]|\\.)*)"\s*:', re.M)

# A Rust line continuation: a backslash, the newline, then the next line's leading whitespace.
LINE_CONTINUATION = re.compile(r"\\\n[ \t]*")


def rust_id(body: str) -> str:
    """The string a Rust literal body actually produces, for the escapes a message id can hold.

    This is not a general Rust unescaper and deliberately so — a half-implemented one would be worse
    than a documented limit. Two escapes matter, and both of them break the lookup silently if left
    encoded:

    * `\\<newline>` is a *line continuation*: Rust drops the newline **and** the next line's leading
      whitespace, so a sentence wrapped for the source editor is one string at runtime. Recording the
      id with the newline in it produces a key no call site can ever match, and the label reads
      English forever — the exact defect this script exists to catch, hidden inside the catcher.
    * `\\"` is a quote. Same failure, one character wide.

    Before iteration 95 the pattern could not cross a newline at all (`re`'s `.` does not match one
    unless asked), so a multi-line id was not recorded *wrongly* — it was not recorded at all, and
    six of them were sitting in the source while `--coverage` reported 100 %.
    """
    return LINE_CONTINUATION.sub("", body).replace('\\"', '"')


def strip_comments(text: str) -> str:
    """Blank out `//`, `///`, `//!` and `/* … */`, keeping every line's length and numbering.

    A doc comment that *discusses* the layer (`a tr(match …) would hide nine ids`) is not a call site.
    Without this the checker reports its own documentation as a computed message id — which is exactly
    what happened the first time these comments were written.
    """
    out: list[str] = []
    index = 0
    length = len(text)
    while index < length:
        char = text[index]
        if char == '"':
            start = index
            index += 1
            while index < length:
                if text[index] == "\\":
                    index += 2
                    continue
                if text[index] == '"':
                    index += 1
                    break
                index += 1
            out.append(text[start:index])
            continue
        if char == "/" and text.startswith("//", index):
            end = text.find("\n", index)
            end = length if end < 0 else end
            out.append(" " * (end - index))
            index = end
            continue
        if char == "/" and text.startswith("/*", index):
            end = text.find("*/", index + 2)
            end = length if end < 0 else end + 2
            out.append("".join("\n" if c == "\n" else " " for c in text[index:end]))
            index = end
            continue
        out.append(char)
        index += 1
    return "".join(out)


def message_ids() -> set[str]:
    """Every message id the interface draws.

    The layer's own directory is skipped, for the same reason [`computed_calls`] skips it: `tr_args`
    forwards its own id to `tr`, and `i18n/mod.rs` also holds ids in its **tests** — a fixture like
    `Saved {n} notes` is not a string any reader can see. Counting it would put a test in front of a
    translator (which is how `scripts/i18n_task.py --export` found this) and would make every
    coverage figure one too high.
    """
    ids: set[str] = set()
    for path in SOURCE_ROOT.rglob("*.rs"):
        if "i18n" in path.parts:
            continue
        for body in TR_LITERAL.findall(strip_comments(path.read_text(encoding="utf-8"))):
            ids.add(rust_id(body))
    return ids


def computed_calls() -> list[str]:
    """`tr(` calls whose argument is not a string literal, outside the layer itself.

    The layer is exempt on purpose: `tr_args` forwards its own id to `tr`, and that is the one place
    an id is legitimately a variable. Everywhere else a computed id would be invisible to this script
    and to a translator, so it is refused rather than tolerated.
    """
    offenders: list[str] = []
    for path in SOURCE_ROOT.rglob("*.rs"):
        if "i18n" in path.parts:
            continue
        text = strip_comments(path.read_text(encoding="utf-8"))
        for pattern in (TR_ANY, TR_IN_ANY):
            for match in pattern.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                offenders.append(f"{path.relative_to(ROOT)}:{line}")
    return offenders


def duplicate_keys(path: Path) -> list[str]:
    keys = KEY_LINE.findall(path.read_text(encoding="utf-8"))
    seen: set[str] = set()
    duplicates: list[str] = []
    for key in keys:
        if key in seen and key not in duplicates:
            duplicates.append(key)
        seen.add(key)
    return duplicates


def load(path: Path) -> dict[str, str]:
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise ValueError("a catalog must be a JSON object of message id to text")
    for key, value in data.items():
        if not isinstance(value, str) or not value.strip():
            raise ValueError(f"{key!r} does not hold a non-empty string")
    return data


def check() -> int:
    used = message_ids()
    failures: list[str] = []

    for offender in computed_calls():
        failures.append(f"{offender}: tr() is called with something that is not a string literal")

    catalogs = sorted(CATALOG_ROOT.glob("*.json"))
    if not catalogs:
        failures.append(f"no catalogs under {CATALOG_ROOT.relative_to(ROOT)}")

    for path in catalogs:
        name = path.name
        try:
            catalog = load(path)
        except (ValueError, json.JSONDecodeError) as error:
            failures.append(f"{name}: {error}")
            continue
        for key in duplicate_keys(path):
            failures.append(f"{name}: {key!r} appears twice; the later value wins silently")
        for key, value in catalog.items():
            if key not in used:
                failures.append(
                    f"{name}: {key!r} is not a message id in the source any more (dead translation)"
                )
            want = set(PLACEHOLDER.findall(key))
            have = set(PLACEHOLDER.findall(value))
            if want != have:
                failures.append(
                    f"{name}: {key!r} has slots {sorted(want)} but its translation has {sorted(have)}"
                )

    if failures:
        for failure in failures:
            print(f"FAIL {failure}", file=sys.stderr)
        print(f"{len(failures)} catalog failure(s)", file=sys.stderr)
        return 1
    print(f"ok: {len(used)} message ids, {len(catalogs)} catalog(s)")
    return 0


def coverage() -> int:
    """Invariant 6: a shipped catalog translates every message id the source draws.

    A gap is not a broken file — the fallback rule makes it safe — but it is a label the reader sees
    in the wrong language, and `--report` does not fail, so it is exactly the kind of drift that
    waits a year to be noticed. This mode is the audit's answer: it names the catalog and the ids it
    is missing, and it fails, so a label added without a translation is caught the day it lands.
    """
    used = message_ids()
    failures: list[str] = []
    for path in sorted(CATALOG_ROOT.glob("*.json")):
        catalog = load(path)
        missing = sorted(msgid for msgid in used if msgid not in catalog)
        if not missing:
            continue
        shown = missing[:10]
        failures.append(f"{path.name}: {len(missing)} untranslated message id(s)")
        for msgid in shown:
            failures.append(f"  {msgid!r}")
        if len(missing) > len(shown):
            failures.append(f"  … and {len(missing) - len(shown)} more")

    if failures:
        for failure in failures:
            print(f"FAIL {failure}", file=sys.stderr)
        print(f"{len(failures)} coverage failure(s)", file=sys.stderr)
        return 1
    print(f"ok: every catalog covers all {len(used)} message ids")
    return 0


def report() -> int:
    used = message_ids()
    print(f"{len(used)} message ids in the source")
    for path in sorted(CATALOG_ROOT.glob("*.json")):
        catalog = load(path)
        covered = sum(1 for key in used if key in catalog)
        share = (100.0 * covered / len(used)) if used else 0.0
        print(f"  {path.stem}: {covered}/{len(used)} ({share:.0f}%)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--coverage", action="store_true")
    parser.add_argument("--report", action="store_true")
    args = parser.parse_args()
    if args.report:
        return report()
    if args.coverage:
        return coverage()
    return check()


if __name__ == "__main__":
    raise SystemExit(main())
