# ADR-0141: Iteration 89 first — the Windows spell-check host is owned by the worker

- Status: Accepted
- Date: 2026-10-21
- Related: ADR-0115, ADR-0090

## Context

ADR-0115 moved macOS spell checking into the process (`NSSpellChecker`) and removed the per-pass
launch. Windows stayed behind: `spellcheck_command()` started `powershell.exe` for **every pass**, and
every start re-ran `Add-Type`, which recompiles the whole C# bridge. Measured on this host, one word:

| path | per pass |
|---|---|
| one process per pass | **645 ms** |
| one long-lived host, same C# | **215 ms** |

A keystroke costs a pass, so the reader paid a launch on almost every one — the exact defect ADR-0115
named on macOS, in a different platform module.

## Decision

**One `powershell.exe` host for the lifetime of the spellcheck worker, and the worker is its owner.**

- `platform::windows::spellcheck_scan` sends a line to the host's stdin and reads two answers
  (ranges, then corrections) from its stdout. The protocol is unchanged — still line-based UTF-8 —
  so the algorithm (dictionary intersection, caps, per-word corrections) is the one that was measured.
- **A request carries a timeout.** A host that does not answer in time is killed, and the error is
  reported rather than the thread blocked; the next pass spawns a fresh host. A hung PowerShell must
  never be able to stop the worker.
- **The worker releases what it owns.** `SpellcheckWorker`'s loop ends by calling
  `platform_spellcheck_shutdown`, which stops the host on Windows and is a no-op on macOS and
  elsewhere. The reader asked for "optimisation without a process spam"; an orphan `powershell.exe`
  after a normal exit would be the same spam in another shape.
- **The host exits when its stdin closes**, which is the abnormal-exit case.

## Consequences

- A pass costs the exchange, not the launch: 215 ms against 645 ms for the first word on this host.
- `crates/app/src/platform/windows.rs` owns the lifecycle (start, ready handshake, exchange, timeout,
  restart, stop); `crates/app/src/spellcheck.rs` owns the thread that owns it.
- The boundary-keystroke autocorrect is untouched: it reads the pass's suggestions, which is what
  ADR-0090 already does on both platforms.
- Pinned by `platform::windows::tests`, including `a_second_pass_reuses_the_running_host` and the
  real-API check `the_system_checker_flags_a_typo_and_offers_a_correction` — the ranges and the
  per-word corrections come from the actual Windows Spell Checking API, not from a fixture.
