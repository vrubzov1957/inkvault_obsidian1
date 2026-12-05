#!/usr/bin/env python3
"""Resolve the effective cargo-packager configuration for InkVault.

The committed ``packager.json`` is the base configuration; the two numbers that decide *what this
build is* come from the workspace manifest through :mod:`project_version`, so the packaged artifact
is named ``InkVault-0.1.120-macos-arm64.dmg`` for the same reason the About panel says ``0.1.120``:
one config file, one answer, for the binary and for the bundle (ADR-0221, ADR-0278).

Why a raw JSON string instead of a file: when ``--config`` points at a *file*,
cargo-packager changes the working directory to that file's parent before resolving the
remaining relative paths, and it also derives the app ``name`` from the nearest
``Cargo.toml``/``package.json`` — which makes it call ``set_current_dir`` on the config
file itself and fail with a misleading ``Not a directory (os error 20)``. Passing the
resolved configuration as a JSON string keeps the working directory untouched, so every
repository-relative path keeps resolving from the repository root.

Overrides, all optional, all ignored when empty:

  INKVAULT_SIGNING_IDENTITY / APPLE_SIGNING_IDENTITY  macos.signingIdentity
  INKVAULT_ENTITLEMENTS                               macos.entitlements
  INKVAULT_FORMATS                                    formats (comma separated)
  INKVAULT_VERSION                                    version (replaces the derived one)
  INKVAULT_OUT_DIR                                    outDir
  INKVAULT_BINARIES_DIR                               binariesDir
  INKVAULT_BEFORE_PACKAGING_COMMAND                   beforePackagingCommand

Usage:

  packager_config.py                              merged configuration as JSON
  packager_config.py --field macos.entitlements   one field of the merged configuration
  packager_config.py --print-version              the version this build is packaged as
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

import project_version

ROOT = Path(__file__).resolve().parents[1]
BASE_CONFIG = ROOT / "packager.json"

#: Environment variable -> dotted path inside the configuration.
ENV_OVERRIDES = {
    "INKVAULT_FORMATS": "formats",
    "INKVAULT_VERSION": "version",
    "INKVAULT_OUT_DIR": "outDir",
    "INKVAULT_BINARIES_DIR": "binariesDir",
    "INKVAULT_BEFORE_PACKAGING_COMMAND": "beforePackagingCommand",
    "INKVAULT_ENTITLEMENTS": "macos.entitlements",
}

#: Signing identity, first non-empty variable wins.
IDENTITY_VARIABLES = ("INKVAULT_SIGNING_IDENTITY", "APPLE_SIGNING_IDENTITY")

#: Overrides whose value is a comma-separated list rather than a scalar.
LIST_FIELDS = {"formats"}


def fail(message: str) -> None:
    print(f"packager_config: {message}", file=sys.stderr)
    raise SystemExit(1)


def environment(name: str) -> str:
    """Return a stripped environment value, treating blank as unset."""
    return os.environ.get(name, "").strip()


def set_path(config: dict, dotted: str, value: object) -> None:
    parts = dotted.split(".")
    node = config
    for part in parts[:-1]:
        child = node.get(part)
        if not isinstance(child, dict):
            child = {}
            node[part] = child
        node = child
    node[parts[-1]] = value


def get_path(config: dict, dotted: str) -> object:
    node: object = config
    for part in dotted.split("."):
        if not isinstance(node, dict) or part not in node:
            return None
        node = node[part]
    return node


def load_base() -> dict:
    try:
        raw = BASE_CONFIG.read_text(encoding="utf-8")
    except OSError as error:
        fail(f"cannot read {BASE_CONFIG}: {error}")
    try:
        config = json.loads(raw)
    except json.JSONDecodeError as error:
        fail(f"{BASE_CONFIG} is not valid JSON: {error}")
    if not isinstance(config, dict):
        fail(f"{BASE_CONFIG} must contain a JSON object")
    return config


def workspace_version() -> str:
    """The release, read from the workspace manifest by the one module that parses it."""
    return project_version.release()


def resolve() -> dict:
    config = load_base()

    # cargo-packager 0.11.x resolves an unset `name` by changing into the config file
    # itself, which fails with ENOTDIR on a regular file. An explicit name also pins the
    # value that `--packages` filtering compares against, so require it here rather than
    # letting the packager crash with an unrelated-looking I/O error.
    if not str(config.get("name") or "").strip():
        fail(
            'packager.json must set a non-empty "name" (for example "inkvault-app"); '
            "cargo-packager 0.11.x fails with a misleading "
            '"Not a directory (os error 20)" without it'
        )

    # The version is derived, not read from the base file: `packager.json` carries the same version so
    # the bundler has something valid on its own, and this is what hands it to cargo-packager — the
    # same string `crates/app/build.rs` put in the binary (ADR-0221, ADR-0278).
    set_path(config, "version", project_version.version())

    for variable, dotted in ENV_OVERRIDES.items():
        raw = environment(variable)
        if not raw:
            continue
        if dotted in LIST_FIELDS:
            items = [item.strip() for item in raw.split(",") if item.strip()]
            if not items:
                fail(f"{variable} does not contain any value")
            set_path(config, dotted, items)
        else:
            set_path(config, dotted, raw)

    identity = next((environment(name) for name in IDENTITY_VARIABLES if environment(name)), "")
    if identity:
        set_path(config, "macos.signingIdentity", identity)

    return config


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("--field", metavar="PATH", help="print one dotted field of the resolved configuration")
    parser.add_argument(
        "--print-version",
        action="store_true",
        help="print the resolved version and fail when it drifts from Cargo.toml",
    )
    args = parser.parse_args()

    config = resolve()

    if args.print_version:
        version = str(get_path(config, "version") or "").strip()
        if not version:
            fail("the resolved configuration does not define a version")
        # The base file carries the release, so a drift there is a real error; an explicit
        # `INKVAULT_VERSION` is a deliberate override and is not compared with anything.
        if not environment("INKVAULT_VERSION"):
            declared = workspace_version()
            committed = str(get_path(load_base(), "version") or "").strip()
            if committed != declared:
                fail(f"version drift: Cargo.toml declares {declared}, packager.json declares {committed}")
        print(version)
        return

    if args.field:
        value = get_path(config, args.field)
        if value is None:
            fail(f"{args.field} is not set in the resolved configuration")
        print(json.dumps(value) if isinstance(value, (dict, list)) else value)
        return

    print(json.dumps(config, separators=(",", ":")))


if __name__ == "__main__":
    main()
