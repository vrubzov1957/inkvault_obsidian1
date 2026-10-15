#!/usr/bin/env python3
"""Find apostrophes that close a `bash -c '...'` body early in scripts/source-audit.sh.

The audit embeds Python heredocs inside single-quoted `bash -c '...'` bodies. A literal apostrophe
anywhere in such a body (prose comments included) closes the shell string early, so the next physical
line is executed as a shell command. Iteration 77 traced an abort that had been hiding 17 failing
guards to exactly one such apostrophe, so this checker is kept to catch the next one.

Legitimate quoting inside the body is one of the two standard escapes:
    '"'"'      close, double-quote a single quote, reopen
    '\''       close, escaped single quote, reopen
Both are skipped. A `'` followed only by whitespace to end of line is the intended terminator.

Only lines that *begin* a guard are treated as body openers, so prose elsewhere in the script that
happens to mention the opener cannot be mistaken for one.
"""

from __future__ import annotations

import sys
from pathlib import Path

OPEN = "bash -c '"
PREFIX = "check "
ESCAPES = ("'\"'\"'", "'\\''")


def main(path: Path) -> int:
    lines = path.read_text().split("\n")
    problems: list[str] = []
    index = 0
    while index < len(lines):
        line = lines[index]
        if not line.startswith(PREFIX) or OPEN not in line:
            index += 1
            continue
        col = line.index(OPEN) + len(OPEN)
        row = index
        while row < len(lines):
            text = lines[row]
            while col < len(text):
                if text[col] != "'":
                    col += 1
                    continue
                escape = next((e for e in ESCAPES if text.startswith(e, col)), None)
                if escape is not None:
                    col += len(escape)
                    continue
                if not text[col + 1 :].strip():
                    break  # intended terminator (trailing whitespace allowed)
                problems.append(
                    f"  line {row + 1} col {col}: ...{text[max(0, col - 70) : col + 30]}..."
                )
                break
            else:
                row += 1
                col = 0
                continue
            break
        index = max(row, index) + 1

    if problems:
        print("FAIL: an apostrophe closes a single-quoted body early:")
        print("\n".join(problems))
        return 1
    print("OK: no apostrophe closes a guard body early")
    return 0


if __name__ == "__main__":
    target = Path(sys.argv[1] if len(sys.argv) > 1 else "scripts/source-audit.sh")
    sys.exit(main(target))
