#!/usr/bin/env python3
"""The one place a script asks InkVault what version it is (iteration 103, ADR-0221, ADR-0278).

``Cargo.toml`` holds both numbers and nothing else does:

    [workspace.package]
    version = "0.1.119"

    [workspace.metadata.inkvault]
    iteration = 119

The patch number **is** the iteration, and ``crates/app/build.rs`` injects the manifest version
unchanged (``0.1.119``) into the binary. A positive iteration must equal the patch; ``iteration = 0``
means a release and accepts any version. The two keys are the only numbers, and the version string
never carries a suffix or a trailing ``-``.

Every packaging path goes through this module rather than through its own regex:

    scripts/packager_config.py     resolves the cargo-packager ``version`` field
    scripts/package_portable.py    stamps INSTALL.txt
    Justfile                       prints it, and names artifacts with it

Usage:

    project_version.py                 the version a human reads, e.g. 0.1.119
    project_version.py --release       the declared version, e.g. 0.1.119
    project_version.py --iteration     the iteration, e.g. 119
    project_version.py --export        shell assignments for a recipe
    project_version.py --check         every copy of the version agrees with the manifest
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "Cargo.toml"
PACKAGER = ROOT / "packager.json"

#: The table the iteration lives in, and the key it lives under. Kept in step with `build.rs`.
ITERATION_TABLE = "[workspace.metadata.inkvault]"
ITERATION_KEY = "iteration"

#: The `version` key of the `[workspace.package]` table.
WORKSPACE_VERSION = re.compile(r'(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')


def fail(message: str) -> None:
    print(f"project_version: {message}", file=sys.stderr)
    raise SystemExit(1)


def manifest_text() -> str:
    try:
        return MANIFEST.read_text(encoding="utf-8")
    except OSError as error:
        fail(f"cannot read {MANIFEST}: {error}")


def release() -> str:
    """The release number, from `[workspace.package] version`."""
    match = WORKSPACE_VERSION.search(manifest_text())
    if not match:
        fail("workspace.package version not found in Cargo.toml")
    return match.group(1)


def iteration() -> int:
    """The iteration, from `[workspace.metadata.inkvault] iteration`, normalised like `build.rs`.

    Line-oriented and strict about *where* the key is: the table ends at the next `[` header, so an
    `iteration` key elsewhere in the manifest cannot be mistaken for this one.

    `0` and an absent key are both "this is a release". A negative value or a non-integer is a typo
    that cannot name a build, so it fails here instead of being silently treated as a release. A
    positive iteration must equal the version's patch component; [`check`] and [`version`] enforce
    that agreement.
    """
    in_table = False
    for line in manifest_text().splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if stripped.startswith("["):
            in_table = stripped == ITERATION_TABLE
            continue
        if not in_table:
            continue
        key, _, value = stripped.partition("=")
        if key.strip() != ITERATION_KEY:
            continue
        try:
            number = int(value.strip())
        except ValueError:
            fail(f"{ITERATION_KEY} is not an integer: {value.strip()!r}")
        if number < 0:
            fail(f"{ITERATION_KEY} is negative; 0 means a release")
        return number
    return 0


def version() -> str:
    """The version a human reads: the manifest version, e.g. `0.1.119`."""
    declared = release()
    number = iteration()
    if number > 0:
        patch = declared.split(".")
        if len(patch) < 3 or patch[2] != str(number):
            fail(
                f"version {declared} and iteration {number} disagree; "
                "the patch number must be the iteration"
            )
    return declared


def check() -> None:
    """Fail when a copy of the version disagrees with the manifest.

    There is exactly one copy that cannot be derived: `packager.json`, which the bundler reads from
    disk and which cannot interpolate anything. It carries the same version as `Cargo.toml`; a
    committed file naming an iteration would have to be edited on every iteration and would be wrong
    between the edit and the package.
    """
    declared = release()
    try:
        config = json.loads(PACKAGER.read_text(encoding="utf-8"))
    except OSError as error:
        fail(f"cannot read {PACKAGER.name}: {error}")
    except json.JSONDecodeError as error:
        fail(f"{PACKAGER.name} is not valid JSON: {error}")
    packaged = str(config.get("version") or "").strip()
    if packaged != declared:
        fail(f"version drift: Cargo.toml declares {declared}, packager.json declares {packaged}")
    print(f"ok: {version()} (release {declared}, iteration {iteration()})")


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--release", action="store_true", help="print the release alone")
    group.add_argument("--iteration", action="store_true", help="print the iteration alone")
    group.add_argument(
        "--export",
        action="store_true",
        help="print shell assignments: VERSION, RELEASE and ITERATION",
    )
    group.add_argument(
        "--check",
        action="store_true",
        help="fail when a copy of the release disagrees with the manifest",
    )
    args = parser.parse_args()

    if args.check:
        check()
    elif args.release:
        print(release())
    elif args.iteration:
        print(iteration())
    elif args.export:
        print(f"VERSION={version()}")
        print(f"RELEASE={release()}")
        print(f"ITERATION={iteration()}")
    else:
        print(version())


if __name__ == "__main__":
    main()
