#!/usr/bin/env python3
"""Wrap the interface's English literals in `tr(...)`, and report what is translatable.

Iteration 94, item 5. The message id **is** the English text (`tr("Editor width")`), so converting a
label is a local rewrite of one literal and nothing else: no key has to be invented, no catalog has to
be written, and the text stays visible at the call site.

    scripts/i18n_convert.py --write crates/app/src/ui/window/settings.rs ...
    scripts/i18n_convert.py --dry-run crates/app/src/ui/window/settings.rs
    scripts/i18n_convert.py --inventory          # every message id the source uses, one per line

## What it converts, and what it refuses to

A literal is converted when it looks like prose (starts with a capital, holds a space or a word of four
letters or more) **and** it is not obviously a value. The refusals are the interesting part, because a
converted value is a bug the compiler cannot catch:

* lowercase and identifier-shaped text (`"topbar-drag-left"`, `"editor.selection.background"`) — ids;
* font family names and theme appearance names — resolved by the font catalog and the theme registry,
  which compare them by string, so translating one would select nothing;
* text holding `{`/`}` or a newline — a format template, whose slots have to be named by hand;
* text in a `match` pattern position (`=> "Text"`, `"Text" =>`, `| "Text"`) — not a value at all;
* anything inside `#[cfg(test)] mod tests` — a test asserts on the exact text it produced.

Everything else becomes `tr("…")`. The type is `&'static str` before and after, so a converted site
still compiles wherever it compiled before; the compiler then names the handful of places where a
literal was a `const` initialiser or a pattern, which is the intended workflow: rewrite in bulk, let
the compiler find the exceptions.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

# Font families and theme appearances are *values*: the catalog and the registry look them up by
# string, so a translated name would select nothing. Kept as a literal list rather than derived,
# because the point is that a human decided these are not labels.
VALUE_LITERALS = {
    # Font families shipped with the app and named in Settings.
    "PT Sans", "PT Mono", "Inter", "JetBrains Mono", "SF Mono", "Menlo", "Monaco",
    "Cascadia Code", "Cascadia Mono", "Consolas", "Segoe UI", "Helvetica Neue", "Georgia",
    "Iosevka", "Fira Code", "Source Code Pro", "IBM Plex Mono", "Roboto Mono",
    # Theme appearance names, resolved by the registry.
    "InkVault Light", "InkVault Classic Light", "InkVault Classic Dark", "Horizon Dark",
    "InkVault Aurora", "InkVault Dark", "System",
    # Product names.
    "InkVault", "Git", "WASM", "TTS", "GPU", "CPU",
}

PROSE = re.compile(r"^[A-Z][A-Za-z0-9 ,.:;!?\'’\-–—/()&%+·]*$")
# `re.S` because a Rust string may continue over a line break with a trailing backslash, and without
# DOTALL the `\\.` alternative stops at the newline -- which desynchronises the scan for the rest of
# the file (the next quote starts a match that runs to a quote hundreds of bytes away).
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"', re.S)


def is_prose(text: str) -> bool:
    if len(text) < 3 or len(text) > 160:
        return False
    if text in VALUE_LITERALS:
        return False
    # No escapes, ever: a message id is then byte-for-byte the string the reader sees, which is what
    # lets `--inventory`, the catalogs and the source agree without an unescaper in between.
    if "\\" in text or "\n" in text or "{" in text or "}" in text:
        return False
    if "://" in text or "::" in text:
        return False
    # A path or a dotted id holds a separator and no prose spacing.
    if " " not in text and ("/" in text or "." in text):
        return False
    if not PROSE.match(text):
        return False
    # A single capitalised word of four letters or more ("Apply", "Cancel") is a label; a short one
    # ("PDF", "Git") is an acronym and is left alone.
    if " " not in text:
        return len(text) >= 4 and text[1:].islower()
    return True


def test_regions(source: str) -> list[tuple[int, int]]:
    """Byte spans conversion must not touch: test modules, test functions, and comments.

    Three shapes, because the first version of this function only knew the first one:

    * `#[cfg(test)] mod tests { … }` — the whole module;
    * `#[test] fn … { … }` — a single test function, which is what `ui/syntax.rs` uses;
    * `mod tests { … }` declared without an attribute, because the attribute is on the parent.

    Comments are handled by [`comment_spans`], separately, because a comment can appear anywhere.
    """
    spans: list[tuple[int, int]] = []
    markers = list(re.finditer(r"#\[cfg\(test\)\]|#\[test\]|^\s*mod tests\b", source, re.M))
    for match in markers:
        start = match.start()
        brace = source.find("{", match.end())
        if brace < 0:
            continue
        depth = 0
        index = brace
        while index < len(source):
            char = source[index]
            if char == "{":
                depth += 1
            elif char == "}":
                depth -= 1
                if depth == 0:
                    spans.append((start, index + 1))
                    break
            index += 1
    return spans


def comment_spans(source: str) -> list[tuple[int, int]]:
    """Byte spans of `//`, `///`, `//!` and `/* … */` comments.

    A doc comment that quotes a label (`Whether "Save" has to ask for a path`) is prose about the
    code, not a label in it: wrapping it produces a comment that mentions `tr("Save")` and an import
    nothing uses.
    """
    spans: list[tuple[int, int]] = []
    index = 0
    length = len(source)
    while index < length:
        char = source[index]
        if char == '"':
            # Skip the literal so a `//` inside a string is not read as a comment.
            index += 1
            while index < length:
                if source[index] == "\\":
                    index += 2
                    continue
                if source[index] == '"':
                    break
                index += 1
            index += 1
            continue
        if char == "/" and source.startswith("//", index):
            end = source.find("\n", index)
            end = length if end < 0 else end
            spans.append((index, end))
            index = end
            continue
        if char == "/" and source.startswith("/*", index):
            end = source.find("*/", index + 2)
            end = length if end < 0 else end + 2
            spans.append((index, end))
            index = end
            continue
        index += 1
    return spans


def in_const_item(source: str, position: int) -> bool:
    """Whether `position` sits inside a `const`/`static` item (or a `const fn` body).

    Such a literal cannot become a `tr(...)` call: the language is a runtime setting, so a constant
    has to keep the message id and the **use site** translates it. Two shapes have to be recognised,
    because the first version of this check only saw one of them:

    * a `const NAME: &str = "…"` header in column 0, and a `const TABLE: &[…] = &[…]` whose entries
      are labelled further down;
    * a `const fn title(self) -> &'static str` — the method is not at column 0, it is inside an
      `impl` block, so the item-boundary scan never reaches it.
    """
    head = source[:position]
    for line in reversed(head.split("\n")):
        stripped = line.lstrip()
        if stripped.startswith(("const fn ", "pub const fn ", "pub(crate) const fn ")):
            return True
        if stripped.startswith(
            ("fn ", "pub fn ", "pub(crate) fn ", "impl ", "mod ", "struct ", "enum ", "trait ")
        ):
            return False
        if line and not line[0].isspace():
            return stripped.startswith(("const ", "pub const ", "static ", "pub static "))
    return False


def in_spans(position: int, spans: list[tuple[int, int]]) -> bool:
    return any(start <= position < end for start, end in spans)


# Macros whose first argument is a *format string* and therefore has to stay a literal. A message
# passed to `format!`, `panic!` or `assert!` cannot be a call, so converting one is a compile error --
# and a deliberate one: those strings are log and failure text, not labels.
# Calls whose string argument is a *developer* message: `.expect("…")` panics, it does not draw.
# `clippy::expect_fun_call` refuses a call inside `expect` for a good reason (the message would be
# built on every successful path), so a converted label there is both wrong and a lint failure.
DEVELOPER_MESSAGES = {"expect", "unwrap_or", "unwrap_or_else", "unwrap_or_default"}

FORMAT_MACROS = {
    "concat", "format", "write", "writeln", "print", "println", "eprintln", "panic",
    "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne",
    "unreachable", "todo", "unimplemented", "compile_error", "matches",
}


def enclosing_call(source: str, position: int) -> tuple[str, bool] | None:
    """The name of the call the character at `position` sits directly inside, if any.

    A backwards paren balance, which is enough here because the only question is whether the literal
    is the argument of `format!`/`assert!`/`concat!`. Parentheses inside string literals are not
    accounted for; a false positive only leaves a label in English, which is the safe direction.
    """
    depth = 0
    index = position - 1
    while index >= 0:
        char = source[index]
        if char == ")":
            depth += 1
        elif char == "(":
            if depth == 0:
                end = index
                start = end - 1
                is_macro = False
                # The `!` sits between the identifier and the paren, so it is consumed first: a scan
                # that starts at the paren finds an empty name and reports "not a macro", which is how
                # `unreachable!("…")` slipped through the first version of this check.
                if start >= 0 and source[start] == "!":
                    is_macro = True
                    start -= 1
                identifier_end = start + 1
                while start >= 0 and (source[start].isalnum() or source[start] == "_"):
                    start -= 1
                name = source[start + 1 : identifier_end]
                return (name, is_macro)
            depth -= 1
        index -= 1
    return None


def convert_source(source: str) -> tuple[str, list[str]]:
    spans = test_regions(source) + comment_spans(source)
    out: list[str] = []
    converted: list[str] = []
    cursor = 0
    for match in LITERAL.finditer(source):
        if in_spans(match.start(), spans):
            continue
        text = match.group(1)
        if not is_prose(text):
            continue
        # Already wrapped: the literal's own quotes are preceded by `tr(`.
        if source[: match.start()].endswith(("tr(", "tr_args(")):
            continue
        # A format-string position (`format!`, `panic!`, `assert!`, `concat!` take a literal) and a
        # developer message (`.expect("…")` panics rather than draws).
        enclosing = enclosing_call(source, match.start())
        if enclosing is not None:
            name, is_macro = enclosing
            if (is_macro and name in FORMAT_MACROS) or (not is_macro and name in DEVELOPER_MESSAGES):
                continue
        after = source[match.end() : match.end() + 12]
        if after.lstrip().startswith("=>"):
            continue
        if after.lstrip().startswith("|"):
            continue
        line_start = source.rfind("\n", 0, match.start()) + 1
        line_prefix = source[line_start : match.start()]
        # A constant table, or a `const fn`: see `in_const_item`.
        if in_const_item(source, match.start()):
            continue
        if re.search(r"(^|[^\w.])(match|use|assert!|assert_eq!|assert_ne!|debug_assert)\b", line_prefix):
            continue
        if line_prefix.rstrip().endswith("|"):
            continue
        out.append(source[cursor : match.start()])
        out.append(f'tr("{text}")')
        cursor = match.end()
        converted.append(text)
    if not converted:
        return source, []
    out.append(source[cursor:])
    return "".join(out), converted


def ensure_import(source: str) -> str:
    """Make `tr` nameable in this file, at the top level.

    The import goes **before the first top-level `use`**, not after the last one: a file whose only
    `use` lines are inside functions (or inside a `#[cfg(test)]` module) would otherwise get the
    import in a scope that cannot see it, and the compiler reports a missing function rather than a
    misplaced import. `rustfmt` sorts the block afterwards, so the position costs nothing.
    """
    if re.search(r"use crate::i18n::tr;", source):
        return source
    if re.search(r"use crate::i18n::\{[^}]*\btr\b", source):
        return source
    lines = source.splitlines(keepends=True)
    for position, line in enumerate(lines):
        if line.startswith("use ") or line.startswith("pub use "):
            lines.insert(position, "use crate::i18n::tr;\n")
            return "".join(lines)
    # A file with no imports at all: after the module doc comment, before the first item.
    insert = 0
    for position, line in enumerate(lines):
        if not line.startswith("//!"):
            insert = position
            break
    lines.insert(insert, "\nuse crate::i18n::tr;\n")
    return "".join(lines)


def inventory(root: Path) -> list[str]:
    """Every message id the source passes to `tr`, sorted and unique."""
    ids: set[str] = set()
    for path in root.rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r'(?<![A-Za-z0-9_])(?:tr|tr_args)\(\s*"((?:[^"\\]|\\.)*)"', text):
            ids.add(match.group(1))
    return sorted(ids)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("paths", nargs="*", type=Path)
    parser.add_argument("--write", action="store_true", help="rewrite the files in place")
    parser.add_argument("--dry-run", action="store_true", help="report only (the default)")
    parser.add_argument("--inventory", action="store_true", help="list every message id in use")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path("crates/app/src"),
        help="source root for --inventory",
    )
    args = parser.parse_args()

    if args.inventory:
        for msgid in inventory(args.root):
            print(msgid)
        return 0

    total = 0
    for path in args.paths:
        # A test file asserts on the text it produced, so its literals are expectations, not labels.
        # `#[cfg(test)] mod tests` is skipped inside `convert_source`; this catches the sibling files
        # that are pulled in with `#[cfg(test)] mod tests;`.
        if "test" in path.stem:
            continue
        source = path.read_text(encoding="utf-8")
        converted_source, converted = convert_source(source)
        if not converted:
            continue
        total += len(converted)
        print(f"{path}: {len(converted)} literals")
        for text in converted:
            print(f"    {text}")
        if args.write:
            path.write_text(ensure_import(converted_source), encoding="utf-8")
    print(f"total: {total}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
