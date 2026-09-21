#!/usr/bin/env python3
"""Resolve the effective cargo-packager configuration for InkVault.

The committed ``packager.json`` stays the single source of truth. This helper applies
the overrides cargo-packager 0.11.x cannot read by itself and prints the merged
configuration, either as JSON for ``cargo packager --config`` or as one field value for
shell scripts.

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
  INKVAULT_VERSION                                    version
  INKVAULT_OUT_DIR                                    outDir
  INKVAULT_BINARIES_DIR                               binariesDir
  INKVAULT_BEFORE_PACKAGING_COMMAND                   beforePackagingCommand

Usage:

  packager_config.py                              merged configuration as JSON
  packager_config.py --field macos.entitlements   one field of the merged configuration
  packager_config.py --print-version              resolved version, checked against Cargo.toml
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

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

#: Matches the ``version`` key of the ``[workspace.package]`` table in Cargo.toml.
WORKSPACE_VERSION = re.compile(r'(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')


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
    try:
        text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    except OSError as error:
        fail(f"cannot read Cargo.toml: {error}")
    match = WORKSPACE_VERSION.search(text)
    if not match:
        fail("workspace.package version not found in Cargo.toml")
    return match.group(1)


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
        # Only meaningful when the version was not deliberately overridden.
        if not environment("INKVAULT_VERSION"):
            declared = workspace_version()
            if declared != version:
                fail(f"version drift: Cargo.toml declares {declared}, packager.json declares {version}")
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
