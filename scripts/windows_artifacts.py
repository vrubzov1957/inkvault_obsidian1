#!/usr/bin/env python3
"""Inspect and verify the Windows artifacts that ``scripts/package_windows.sh`` produces.

Four subcommands, each answering one question the packaging script cannot answer with shell
built-ins:

  arch <exe>        print the architecture the executable was built for (x86_64, aarch64, ...)
  pe <exe>          fail unless the file is a Windows PE image, reporting what it is
  checksums <dir>   verify every ``*.sha256`` sidecar in a directory
  archive <zip> <dir>   fail unless the archive contains exactly the directory it was built from

Why the architecture comes from the executable and not from the shell: ``uname -m`` under MSYS2
reports the emulation environment, and ``%PROCESSOR_ARCHITECTURE`` is an environment variable that a
stale shell can still hold from an earlier build. The PE header is written by the linker that
produced the file, so it cannot disagree with the file. Naming the output folder after it is what
keeps ``dist/windows-x86_64/`` from ever holding an arm64 binary under an x86_64 name.
"""

from __future__ import annotations

import argparse
import hashlib
import platform
import re
import struct
import sys
import zipfile
from pathlib import Path

#: PE machine type -> the spelling used in artifact names (matching `normalize_arch` in
#: scripts/package_portable.py, and the names scripts/install-portable.ps1 downloads).
PE_MACHINES = {
    0x014C: "x86",
    0x8664: "x86_64",
    0xAA64: "aarch64",
    0x01C0: "arm",
    0x01C4: "arm",
}

#: Host spellings -> the artifact spelling. `platform.machine()` answers `AMD64` on Windows Python,
#: `x86_64` under MSYS2 and WSL and `ARM64` on Windows on Arm; none of those is a name an artifact
#: may carry, because the zip is named by `normalize_arch` in scripts/package_portable.py. The
#: mapping is deliberately the same one, so the folder and the archive cannot disagree.
HOST_ARCH_ALIASES = {
    "amd64": "x86_64",
    "x86_64": "x86_64",
    "x64": "x86_64",
    "arm64": "aarch64",
    "aarch64": "aarch64",
    "x86": "x86",
    "i386": "x86",
    "i686": "x86",
    "arm": "arm",
}


def canonical_arch(value: str) -> str:
    """The artifact spelling of an architecture name."""
    normalized = value.lower()
    return HOST_ARCH_ALIASES.get(normalized, normalized)


def fail(message: str) -> None:
    print(f"windows-artifacts: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_pe(path: Path) -> tuple[int, str, int]:
    """Return ``(machine, architecture, subsystem)`` for a PE image, or fail with what it actually is."""
    try:
        data = path.read_bytes()
    except OSError as error:
        fail(f"cannot read {path}: {error}")
    if not data.startswith(b"MZ"):
        fail(
            f"{path} is not a Windows executable (it does not start with the MZ header); "
            f"a stale or foreign target/release/inkvault.exe is the usual cause"
        )
    # e_lfanew is the offset of the PE signature, at a fixed place inside the DOS header.
    if len(data) < 0x40:
        fail(f"{path} is truncated: no PE header offset")
    (pe_offset,) = struct.unpack_from("<I", data, 0x3C)
    if pe_offset + 6 > len(data) or data[pe_offset : pe_offset + 4] != b"PE\0\0":
        fail(f"{path} has no PE signature; it is not a linkable Windows image")
    (machine,) = struct.unpack_from("<H", data, pe_offset + 4)
    architecture = PE_MACHINES.get(machine)
    if architecture is None:
        fail(f"{path} uses unknown PE machine type 0x{machine:04X}")
    # The optional header follows the 20-byte COFF header; the subsystem is its 68th byte in both
    # PE32 and PE32+, which is what tells a GUI program from a console one.
    optional_header = pe_offset + 24
    if optional_header + 70 > len(data):
        fail(f"{path} has no optional header; it is not a linked executable")
    (subsystem,) = struct.unpack_from("<H", data, optional_header + 68)
    return machine, architecture, subsystem


def command_arch(args: argparse.Namespace) -> None:
    path = Path(args.exe)
    if not path.is_file():
        # Nothing has been built yet: fall back to the host, which is what the build is about to
        # target anyway. The answer is canonicalised, because this fallback is what used to print
        # `AMD64` and name the output folder `dist/windows-AMD64/` while the archive inside it was
        # `InkVault-windows-x86_64.zip` -- a tree that could never pass its own verification.
        # The `pe` check runs afterwards and turns a wrong guess into a failure.
        print(canonical_arch(platform.machine()))
        return
    print(read_pe(path)[1])


def command_pe(args: argparse.Namespace) -> None:
    path = Path(args.exe)
    if not path.is_file():
        fail(f"{path} not found")
    _, architecture, subsystem = read_pe(path)
    size = path.stat().st_size
    if size < 1_000_000:
        # A GUI binary of this workspace is tens of megabytes; anything this small is a stub, a
        # build-script leftover or a truncated file, and it would "work" until it is launched.
        fail(f"{path} is only {size} bytes, which is not a complete application executable")
    # 2 is IMAGE_SUBSYSTEM_WINDOWS_GUI, 3 is IMAGE_SUBSYSTEM_WINDOWS_CUI. A console subsystem in a
    # release build means Explorer opened a terminal window next to the editor, which is the visible
    # symptom of the `windows_subsystem` attribute going missing.
    kind = {2: "gui", 3: "console"}.get(subsystem, f"subsystem {subsystem}")
    print(f"PE image: {path.name} ({architecture}, {kind}, {size} bytes)")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def command_checksums(args: argparse.Namespace) -> None:
    directory = Path(args.directory)
    sidecars = sorted(directory.glob("*.sha256"))
    if not sidecars:
        fail(f"no .sha256 sidecar found in {directory}")
    for sidecar in sidecars:
        text = sidecar.read_text(encoding="utf-8").strip()
        match = re.match(r"^([0-9a-fA-F]{64})\s+\*?(.+)$", text)
        if not match:
            fail(f"{sidecar} is not in '<sha256>  <name>' form")
        expected, name = match.group(1).lower(), match.group(2).strip()
        target = directory / name
        if not target.is_file():
            fail(f"{sidecar} describes {name}, which is not in {directory}")
        actual = sha256(target)
        if actual != expected:
            fail(f"{name} does not match its sidecar ({actual} != {expected})")
        print(f"  {name}  {actual}")


def command_archive(args: argparse.Namespace) -> None:
    archive = Path(args.archive)
    source = Path(args.directory)
    if not archive.is_file():
        fail(f"{archive} not found")
    with zipfile.ZipFile(archive) as handle:
        archived = {
            name.partition("/")[2]
            for name in handle.namelist()
            if not name.endswith("/")
        }
        names = [name for name in handle.namelist() if not name.endswith("/")]
    roots = {name.split("/")[0] for name in names}
    if roots != {source.name}:
        fail(f"{archive} must contain a single {source.name}/ directory, found {sorted(roots)}")
    on_disk = {
        str(path.relative_to(source)).replace("\\", "/") for path in source.rglob("*") if path.is_file()
    }
    missing = sorted(on_disk - archived)
    extra = sorted(archived - on_disk)
    if missing or extra:
        fail(
            f"{archive} and {source} differ: "
            f"only in the folder {missing}, only in the archive {extra}"
        )
    print(f"  archive matches {source}: {len(archived)} files")


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    subparsers = parser.add_subparsers(dest="command", required=True)

    arch_parser = subparsers.add_parser("arch", help="print the architecture of a PE executable")
    arch_parser.add_argument("exe", help="path to the built executable")
    arch_parser.set_defaults(handler=command_arch)

    pe_parser = subparsers.add_parser("pe", help="verify that a file is a complete PE executable")
    pe_parser.add_argument("exe", help="path to the built executable")
    pe_parser.set_defaults(handler=command_pe)

    checksum_parser = subparsers.add_parser("checksums", help="verify every .sha256 sidecar")
    checksum_parser.add_argument("directory", help="directory holding the artifacts")
    checksum_parser.set_defaults(handler=command_checksums)

    archive_parser = subparsers.add_parser("archive", help="verify a zip against its source folder")
    archive_parser.add_argument("archive", help="path to the .zip")
    archive_parser.add_argument("directory", help="path to the folder it was built from")
    archive_parser.set_defaults(handler=command_archive)

    args = parser.parse_args()
    args.handler(args)


if __name__ == "__main__":
    main()