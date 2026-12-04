#!/usr/bin/env python3
"""Write the body of a GitHub Release from the iteration's CHANGELOG section.

The release pipeline must describe *this* release, not a commit list. The CHANGELOG already carries
one section per iteration, written for readers, so the workflow extracts the section named by the
iteration in `Cargo.toml` and passes it to `gh release create --notes-file`.

Usage:

    release_notes.py --iteration 119 > release-notes.md
    release_notes.py --iteration 119 --check

The script is deliberately small and dependency-free; a missing section is an error, because a
release without notes is the failure this exists to prevent.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHANGELOG = ROOT / "CHANGELOG.md"

FOOTER = """\
## Portable downloads

Extract the archive for your platform and run `InkVault` — there is no installer and no administrator
right. macOS builds are ad-hoc signed unless the release notes say otherwise; on first launch use
Open from the context menu when Gatekeeper asks.
"""


def fail(message: str) -> None:
    print(f"release_notes: {message}", file=sys.stderr)
    raise SystemExit(1)


def section(iteration: int) -> str:
    try:
        text = CHANGELOG.read_text(encoding="utf-8")
    except OSError as error:
        fail(f"cannot read {CHANGELOG}: {error}")
    heading = re.compile(rf"^## Iteration {iteration}\b[^\n]*\n", re.MULTILINE)
    match = heading.search(text)
    if not match:
        fail(f"CHANGELOG.md has no '## Iteration {iteration}' section")
    rest = text[match.end() :]
    end = re.search(r"^## ", rest, re.MULTILINE)
    body = rest[: end.start()] if end else rest
    body = body.strip()
    if not body:
        fail(f"the iteration {iteration} section is empty")
    return body


def render(iteration: int) -> str:
    return f"{section(iteration)}\n\n{FOOTER}"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--iteration", type=int, required=True)
    parser.add_argument(
        "--check",
        action="store_true",
        help="validate the section exists instead of printing the body",
    )
    args = parser.parse_args()
    body = render(args.iteration)
    if args.check:
        print(f"ok: Iteration {args.iteration} notes ({len(body)} bytes)")
    else:
        sys.stdout.write(body)


if __name__ == "__main__":
    main()
