#!/usr/bin/env python3
"""Resolve the build stamp that ``crates/app/build.rs`` embeds in the binary.

The About panel reports when the binary was compiled and which commit it came from. Those are
compile-time facts, so the packaging scripts and CI have to hand them to the build consistently:
leaving them to the environment meant ``just package`` could tell the reader ``unknown`` while a
release artifact carried a real commit, and an incremental rebuild could keep an old timestamp.

This script is the packaging-side resolver for the same values ``build.rs`` emits:

  INKVAULT_BUILD_COMMIT  explicit value, else GITHUB_SHA, else `git rev-parse HEAD`, else `unknown`
  INKVAULT_BUILD_DATE    explicit value, else SOURCE_DATE_EPOCH, else the current UTC minute

Usage:

    build_metadata.py --commit       the commit the binary will report
    build_metadata.py --date         the UTC `YYYY-MM-DD HH:MM UTC` build date
    build_metadata.py --export       shell assignments for `eval`, exported to the build

The date spelling and precedence mirror ``crates/app/build.rs`` so a manual ``just package`` and
a CI release name the same build the same way.
"""

from __future__ import annotations

import argparse
import os
import shlex
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def clean(value: str | None) -> str:
    return (value or "").strip()


def commit() -> str:
    for variable in ("INKVAULT_BUILD_COMMIT", "GITHUB_SHA"):
        value = clean(os.environ.get(variable))
        if value:
            return value
    try:
        result = subprocess.run(
            ["git", "-C", str(ROOT), "rev-parse", "--verify", "HEAD"],
            check=False,
            capture_output=True,
            text=True,
        )
    except OSError:
        result = None
    if result is not None and result.returncode == 0:
        value = clean(result.stdout)
        if value:
            return value
    return "unknown"


def format_utc(seconds: int) -> str:
    return time.strftime("%Y-%m-%d %H:%M UTC", time.gmtime(seconds))


def build_date() -> str:
    explicit = os.environ.get("INKVAULT_BUILD_DATE")
    if explicit is not None:
        cleaned = "".join(character for character in explicit.strip() if character.isprintable())[:40]
        if cleaned:
            return cleaned
    epoch = clean(os.environ.get("SOURCE_DATE_EPOCH"))
    if epoch:
        try:
            seconds = int(epoch)
        except ValueError:
            seconds = -1
        if seconds >= 0:
            return format_utc(seconds)
    return format_utc(int(time.time()))


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--commit", action="store_true", help="print the build commit")
    group.add_argument("--date", action="store_true", help="print the UTC build date")
    group.add_argument(
        "--export",
        action="store_true",
        help="print exported shell assignments for INKVAULT_BUILD_COMMIT and INKVAULT_BUILD_DATE",
    )
    args = parser.parse_args()

    if args.commit:
        print(commit())
    elif args.date:
        print(build_date())
    elif args.export:
        print(f"export INKVAULT_BUILD_COMMIT={shlex.quote(commit())}")
        print(f"export INKVAULT_BUILD_DATE={shlex.quote(build_date())}")
    else:
        print(f"commit={commit()}")
        print(f"date={build_date()}")


if __name__ == "__main__":
    main()
