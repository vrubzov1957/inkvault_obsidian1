#!/usr/bin/env python3
"""Create deterministic-enough portable InkVault archives and SHA-256 sidecars."""
from __future__ import annotations

import argparse
import hashlib
import os
import platform as host_platform
import re
import shutil
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def workspace_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r"(?ms)^\[workspace\.package\].*?^version\s*=\s*\"([^\"]+)\"", text)
    if not match:
        raise SystemExit("workspace.package version not found in Cargo.toml")
    return match.group(1)


def normalize_arch(value: str) -> str:
    value = value.lower()
    if value in {"x86_64", "amd64", "x64"}:
        return "x86_64"
    if value in {"aarch64", "arm64"}:
        return "arm64"
    return re.sub(r"[^a-z0-9_.-]+", "-", value)


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_checksum(path: Path) -> Path:
    sidecar = path.with_name(path.name + ".sha256")
    sidecar.write_text(f"{sha256(path)}  {path.name}\n", encoding="utf-8")
    return sidecar


def copy_optional_docs(stage: Path) -> None:
    for name in ("README.md", "THIRD_PARTY_NOTICES.html"):
        source = ROOT / name
        if source.is_file():
            shutil.copy2(source, stage / name)


def zip_tree(source: Path, output: Path, arc_root: str) -> None:
    with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        if source.is_dir():
            for path in sorted(source.rglob("*")):
                if path.is_file():
                    relative = path.relative_to(source)
                    archive.write(path, Path(arc_root) / relative)
        else:
            archive.write(source, Path(arc_root) / source.name)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--platform", choices=["linux", "windows", "macos"], required=True)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--app", type=Path)
    parser.add_argument("--arch", default=host_platform.machine())
    parser.add_argument("--out-dir", type=Path, default=ROOT / "target" / "packages")
    args = parser.parse_args()

    arch = normalize_arch(args.arch)
    version = workspace_version()
    out_dir = args.out_dir.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="inkvault-portable-") as temp:
        stage_root = Path(temp) / "InkVault"
        stage_root.mkdir()
        copy_optional_docs(stage_root)

        if args.platform == "macos":
            if not args.app or not args.app.is_dir():
                raise SystemExit("--app must point to a packaged InkVault.app directory on macOS")
            app_target = stage_root / "InkVault.app"
            shutil.copytree(args.app, app_target, symlinks=True)
            output = out_dir / f"InkVault-macos-{arch}.zip"
            zip_tree(stage_root, output, "InkVault")
        else:
            if not args.binary or not args.binary.is_file():
                raise SystemExit("--binary must point to the built InkVault executable")
            executable_name = "inkvault.exe" if args.platform == "windows" else "inkvault"
            target = stage_root / executable_name
            shutil.copy2(args.binary, target)
            if args.platform != "windows":
                target.chmod(target.stat().st_mode | 0o111)

            if args.platform == "windows":
                output = out_dir / f"InkVault-windows-{arch}.zip"
                zip_tree(stage_root, output, "InkVault")
            else:
                output = out_dir / f"InkVault-linux-{arch}.tar.gz"
                with tarfile.open(output, "w:gz", format=tarfile.PAX_FORMAT) as archive:
                    archive.add(stage_root, arcname="InkVault", recursive=True)

    sidecar = write_checksum(output)
    print(f"Portable package: {output}")
    print(f"Version: {version}")
    print(f"Checksum: {sidecar}")


if __name__ == "__main__":
    main()
