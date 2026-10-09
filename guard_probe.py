#!/usr/bin/env python3
"""Prove the Iteration 61 source-audit guards are non-vacuous.

A guard is only worth keeping if a regression that should break it actually does. For
every case in the cases JSON this script:

  1. applies an in-place mutation to the named source files (backing each up first),
  2. runs the *specific* audit guard the case targets, as a standalone bash snippet,
  3. asserts that the guard now FAILS (non-zero exit).

If a targeted guard still passes after a mutation designed to break it, the guard is
vacuous -- the mutation did not actually exercise its assertion -- and the script reports
that as a defect. All mutations are reverted before the next case, so the working tree is
never left dirty by a probe run.

Usage:
    python3 -u guard_probe.py <audit_script> <cases_json> --root <repo_root>
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path


def parse_guards(audit_path: Path) -> dict[str, str]:
    """Return ``{guard_label: bash_command_body}`` for every ``check "LABEL" bash -c '...'``.

    The body is the literal argument to ``bash -c`` with the surrounding single quotes
    stripped, so it can be written verbatim to a harness file and executed.
    """
    text = audit_path.read_text(encoding="utf-8")
    guards: dict[str, str] = {}
    lines = text.split("\n")
    i, n = 0, len(lines)
    while i < n:
        line = lines[i]
        m = re.match(r'^check "(?P<label>.*?)" bash -c \'(?P<body>.*)$', line)
        if not m:
            i += 1
            continue
        label = m.group("label")
        body = m.group("body")
        # Single-line guard: the bash -c argument is closed on the same line.
        if body.endswith("'"):
            guards[label] = body[:-1]
            i += 1
            continue
        # Multi-line (heredoc) guard: find the heredoc delimiter and stop at its terminator.
        md = re.search(r'<<"(?P<delim>[A-Za-z0-9_]+)"', body)
        if md:
            delim = md.group("delim")
            parts = [body]
            j = i + 1
            while j < n:
                cur = lines[j]
                parts.append(cur)
                cur_core = cur[:-1] if cur.endswith("'") else cur
                if cur_core.rstrip() == delim:
                    # Drop the bash -c closing quote so the heredoc terminator is exact.
                    parts[-1] = cur_core
                    break
                j += 1
            guards[label] = "\n".join(parts)
            i = j + 1
            continue
        # Fallback: accumulate until a line ending in the bash -c closing quote.
        parts = [body]
        j = i + 1
        while j < n:
            cur = lines[j]
            parts.append(cur)
            if cur.endswith("'"):
                parts[-1] = cur[:-1]
                break
            j += 1
        guards[label] = "\n".join(parts)
        i = j + 1
    return guards


def run_guard(guard_body: str, root: Path) -> tuple[int, str, str]:
    """Execute one guard body as a bash snippet; return ``(rc, stdout, stderr)``."""
    harness = root / ".guard_probe_tmp.sh"
    harness.write_text(guard_body + "\n", encoding="utf-8")
    env = dict(os.environ)
    env["PYTHONUTF8"] = "1"
    env["GIT_OPTIONAL_LOCKS"] = "0"
    try:
        proc = subprocess.run(
            ["bash", str(harness)],
            cwd=str(root),
            env=env,
            capture_output=True,
            text=True,
        )
        return proc.returncode, proc.stdout, proc.stderr
    finally:
        harness.unlink(missing_ok=True)


def apply_mutation(target: Path, find: str, replace: str) -> None:
    text = target.read_text(encoding="utf-8")
    if find not in text:
        raise ValueError(f"mutation find-string not present in {target}: {find!r}")
    if text.count(find) > 1:
        raise ValueError(f"mutation find-string matches >1 time in {target}: {find!r}")
    target.write_text(text.replace(find, replace, 1), encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("audit", help="path to scripts/source-audit.sh")
    ap.add_argument("cases", help="path to the negative-cases JSON")
    ap.add_argument("--root", default=".", help="repo root the guards read paths relative to")
    args = ap.parse_args()

    root = Path(args.root).resolve()
    guards = parse_guards(Path(args.audit))
    cases = json.loads(Path(args.cases).read_text(encoding="utf-8"))["cases"]

    total = len(cases)
    non_vacuous = 0
    failures: list[str] = []

    for case in cases:
        name = case.get("name", "<unnamed>")
        breaks = case.get("breaks", [])
        mutations = case.get("mutations", [])

        missing = [b for b in breaks if b not in guards]
        if missing:
            failures.append(f"[{name}] unknown guard(s) referenced: {missing}")
            continue

        backups: dict[str, str] = {}
        try:
            for mut in mutations:
                rel = mut["file"]
                f = root / rel
                if not f.exists():
                    raise ValueError(f"mutation target missing: {rel}")
                if rel not in backups:
                    backups[rel] = f.read_text(encoding="utf-8")
                apply_mutation(f, mut["find"], mut["replace"])

            case_ok = True
            for b in breaks:
                rc, out, err = run_guard(guards[b], root)
                if rc == 0:
                    case_ok = False
                    tail = lambda s: (s or "").strip()[-240:]
                    failures.append(
                        f"[{name}] guard still PASSES after mutation (VACUOUS): {b}\n"
                        f"    stdout: {tail(out)}\n    stderr: {tail(err)}"
                    )
            if case_ok:
                non_vacuous += 1
        except Exception as exc:  # noqa: BLE001 -- report any probe error, do not abort
            failures.append(f"[{name}] probe error: {exc}")
        finally:
            for rel, content in backups.items():
                (root / rel).write_text(content, encoding="utf-8")

    print(
        f"\nPROBE SUMMARY: non-vacuous={non_vacuous} total={total} "
        f"failures={len(failures)}"
    )
    for f in failures:
        print("  - " + f)
    return 0 if not failures else 1


if __name__ == "__main__":
    raise SystemExit(main())
