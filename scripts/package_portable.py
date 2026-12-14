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

# The release and the iteration live in `Cargo.toml`, not in this file and not in a Rust constant.
# `project_version` is the one resolver every script and every recipe asks; `crates/app/build.rs`
# reads the same two keys for the binary, so the number printed here and the number in the status bar
# cannot drift (ADR-0221). Imported from the sibling module because this script runs as
# `scripts/package_portable.py`, which puts `scripts/` on `sys.path`.
import project_version

ROOT = Path(__file__).resolve().parents[1]

# Markdown file association for the portable archives. macOS gets its association from
# `fileAssociations` in packager.json (cargo-packager writes CFBundleDocumentTypes into the bundle's
# Info.plist); the Linux and Windows archives are not installed by a package manager, so they ship the
# desktop entry / registry script the user runs once. Both are user-scoped and idempotent.
LINUX_DESKTOP_ENTRY = """[Desktop Entry]
Type=Application
Name=InkVault
Comment=Local-first Markdown vault editor
Exec=inkvault %F
Terminal=false
Categories=Office;TextEditor;
MimeType=text/markdown;text/x-markdown;
StartupWMClass=io.inkvault.app
"""

LINUX_INSTALL_SCRIPT = """#!/usr/bin/env bash
# Register InkVault as this user's default Markdown handler. Run once from the extracted directory.
# Idempotent: re-running only rewrites the same desktop entry.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
app_dir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$app_dir"
# Resolve Exec to the extracted location, because a portable archive is not on PATH.
sed "s|^Exec=.*|Exec=$here/inkvault %F|" "$here/inkvault.desktop" > "$app_dir/inkvault.desktop"
chmod 0644 "$app_dir/inkvault.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$app_dir" || true
if command -v xdg-mime >/dev/null 2>&1; then
  xdg-mime default inkvault.desktop text/markdown
  xdg-mime default inkvault.desktop text/x-markdown
fi
printf 'InkVault registered as the Markdown handler (desktop entry: %s)\\n' "$app_dir/inkvault.desktop"
"""

WINDOWS_INSTALL_SCRIPT = """# Register InkVault as the Markdown handler for the current user. Run once from the extracted
# directory. Idempotent: every key is created with -Force, so re-running only rewrites the same keys.
#
# Everything is written under HKCU: no administrator rights are needed and nothing outside this
# user's own registry hive is touched. To undo it, delete HKCU:\\Software\\Classes\\InkVault.md and
# the .md key's default value.
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot 'InkVault.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    throw 'InkVault.exe was not found next to this script'
}
$progId = 'InkVault.md'
New-Item -Path "HKCU:\\Software\\Classes\\.md" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\\Software\\Classes\\.md" -Name '(Default)' -Value $progId
New-Item -Path "HKCU:\\Software\\Classes\\$progId" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\\Software\\Classes\\$progId" -Name '(Default)' -Value 'Markdown Document'
Set-ItemProperty -Path "HKCU:\\Software\\Classes\\$progId" -Name 'Icon' -Value "$exe,0"
New-Item -Path "HKCU:\\Software\\Classes\\$progId\\shell\\open\\command" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\\Software\\Classes\\$progId\\shell\\open\\command" -Name '(Default)' -Value ('"' + $exe + '" "%1"')
Write-Host "InkVault registered as the .md handler"
"""


def write_association_files(stage: Path, platform: str) -> None:
    """Ship the per-platform association payload for the portable archives."""
    if platform == "linux":
        (stage / "inkvault.desktop").write_text(LINUX_DESKTOP_ENTRY, encoding="utf-8")
        script = stage / "install-associations.sh"
        script.write_text(LINUX_INSTALL_SCRIPT, encoding="utf-8")
        script.chmod(0o755)
    elif platform == "windows":
        (stage / "install-associations.ps1").write_text(
            WINDOWS_INSTALL_SCRIPT, encoding="utf-8"
        )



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
    for name in ("LICENSE", "README.md", "THIRD_PARTY_NOTICES.html"):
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
    parser.add_argument("--out-dir", type=Path, default=ROOT / "dist")
    parser.add_argument(
        "--folder",
        action="store_true",
        help=(
            "also write the staged program directory next to the archive, as "
            "<out-dir>/InkVault/. This is the unpacked deliverable the archive contains, kept "
            "next to it so a folder can be handed over without unpacking anything."
        ),
    )
    args = parser.parse_args()

    arch = normalize_arch(args.arch)
    version = project_version.version()
    out_dir = args.out_dir.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="inkvault-portable-") as temp:
        folder = None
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
            # `InkVault.exe` rather than the raw binary name, so the file a user sees in Explorer and
            # in the task manager reads like the product. Everything else is unaffected by the name:
            # the app never resolves its own path.
            executable_name = "InkVault.exe" if args.platform == "windows" else "inkvault"
            target = stage_root / executable_name
            shutil.copy2(args.binary, target)
            if args.platform != "windows":
                target.chmod(target.stat().st_mode | 0o111)
            write_association_files(stage_root, args.platform)

            if args.platform == "windows":
                output = out_dir / f"InkVault-windows-{arch}.zip"
                zip_tree(stage_root, output, "InkVault")
            else:
                output = out_dir / f"InkVault-linux-{arch}.tar.gz"
                with tarfile.open(output, "w:gz", format=tarfile.PAX_FORMAT) as archive:
                    archive.add(stage_root, arcname="InkVault", recursive=True)

        # macOS is excluded deliberately: its deliverable is the application bundle itself, which
        # cargo-packager already writes next to the archive, so there is no separate folder to emit.
        if args.folder and args.platform != "macos":
            # Copied from the staged tree rather than moved, and before the temporary directory is
            # removed: the bytes inside the .zip and the bytes in the folder are the same files, not
            # two builds, and neither can be a leftover from an earlier run.
            folder = out_dir / stage_root.name
            if folder.exists():
                try:
                    shutil.rmtree(folder)
                except OSError as error:
                    raise SystemExit(
                        f"could not replace {folder}: {error}\n"
                        "On Windows a running program keeps its own folder locked. Close InkVault "
                        "if it is running from there, then run the packaging step again."
                    ) from error
            shutil.copytree(stage_root, folder)

    sidecar = write_checksum(output)
    print(f"Portable package: {output}")
    if folder is not None:
        print(f"Program folder:   {folder}")
    print(f"Version: {version}")
    print(f"Checksum: {sidecar}")


if __name__ == "__main__":
    main()
