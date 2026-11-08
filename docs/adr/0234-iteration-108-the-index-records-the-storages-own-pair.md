# ADR-0234: The search index records the storage's own pair, and the repair writes back what it audited

- Status: Accepted
- Date: 2026-11-08
- Scope: iteration 108, from `docs/working/inkvault-iteration-108-worklog-leak-audit.md` §3 and §9 rows 1–3

## Context

The search index's health audit compares a per-file tuple:

```
index row  files.mtime_ns, files.size_bytes
vault tree VaultNode::modified, VaultNode::size   (via expected_search_index_files)
```

Anything that differs is "outdated", and the repair rewrites it. Measured on the reader's machine
over three days, that comparison never came out equal for **any** of the 550 notes:

* `load_note_from_storage` hard-coded `modified: None`, which `map_or(0, …)` turns into `mtime_ns = 0`;
* `index_document` wrote `SystemTime::now()` — the moment of indexing, not the file's timestamp;
* so both repair and incremental indexing stored `0` while the audit expected the real mtime.

The audit therefore could not converge *by construction*: 889 logged passes in one day, up to 395 in
one hour, every pass reading and rewriting all 550 notes (114 h of user CPU over three days), an
`index.sqlite` of 202.8 MiB against 56.8 MiB of source, and — the part that showed up as memory — a
correction-snapshot rebuild and a search re-dispatch per pass.

Two further facts were found while checking the mechanism:

1. The 180 ms re-arm the report attributes to the `IndexHealthFinished` arm is not in this tree. The
   three real assignments of `index_health_due` are the startup arm, an external-workspace event and
   `apply_reconciled_vault` — so the cadence is one pass per vault reconcile, and the cost per pass is
   the leak, not the schedule.
2. The same mismatch exists for a second reason on an encrypted vault: the tree reports the
   *ciphertext* size while the index stored the plaintext length. Fixing only the mtime would have
   left `outdated = every note` on a Cryptomator vault.

## Decision

**A search-index row records the pair the storage reports for the stored object, and nothing else.**

* `LoadedObject` (and `EngineObject`) carry `modified: Option<SystemTime>` and `stored_len: u64`,
  filled from the same `fs` metadata the backend already reads for the object it is returning. A plain
  vault reports the file's mtime and length; an encrypted one reports the ciphertext entry's — which is
  exactly what `VaultNode::modified`/`VaultNode::size` carry, because the scan reads the same fields.
* `load_note_from_storage` returns them instead of `None`. This fixes repair and incremental indexing
  in one place.
* The initial index copies the **tree node** it is already iterating (`StoredFileMeta::from_node`)
  rather than the read's answer: the node is the audit's own source, so the first audit is a no-op even
  if a file changes between the scan and the read.
* The repair writes back **the pair it audited** (`expected_meta`), not a fresh stat. A re-stat can
  observe a newer mtime than the audit did and start a second divergence.
* `index_document` is deleted. Its only caller was the save completion, where the tree is one watcher
  tick stale and a fresh stat is already newer than the write — there is no correct pair to hand it.
  The save path now hands the path to `reindex_vault_deltas`, the same reader the watcher uses, so the
  index is written from the file and never from a guess.

**A repair loop that cannot converge is bounded.** `INDEX_HEALTH_MAX_REPAIR_PASSES = 3`: past three
consecutive passes that still leave work, the audit keeps *looking* and keeps logging `remaining_*`,
but stops rewriting notes. A clean pass clears the count, so an ordinary edit-then-repair sequence
never reaches the cap — only a disagreement the repair cannot fix does.

## Consequences

* The health audit converges: the first pass after indexing finds nothing, and a pass costs one
  read-only query per note instead of a full FTS rewrite.
* An encrypted vault converges for the first time as well, because both sides of the comparison are
  now the same quantity.
* One extra read of a saved note per save, on a background thread (the save worker had already read
  the old bytes for conflict detection). In exchange, one writer remains and it cannot invent a value.
* `StoredFileMeta` is the one place the conversion `SystemTime → i64 nanos` and `u64 → i64` happens, so
  the four writers cannot drift in units or in clamping again.
* A future writer that invents a timestamp is a *permanent* degraded state at worst, not a storm: the
  cap bounds it and the log names it.

## Alternatives considered

* **Compare only the path and the content hash.** Rejected: the hash needs the bytes, which is the read
  the audit exists to avoid, and dropping the size would weaken change detection for a same-mtime edit.
* **Fix only `load_note_from_storage` and leave `index_document` alone.** Rejected: it is the writer
  the audit names explicitly, and its `now()` is wrong for the same reason the zero was — it is not the
  storage's answer.
* **Keep `index_document` and pass it a mtime from the vault tree at the save site.** Rejected: at that
  moment the tree is one watcher tick stale, so the value is a guess with a straight face.
* **Make the audit accept a tolerance window on the mtime.** Rejected: it hides a real divergence
  (a coarse-granularity filesystem, a clock change) behind a number nobody can explain, and the exact
  comparison is what makes "converged" a fact rather than an opinion.
* **Repair with a re-stat instead of the audited pair.** Rejected: two stat calls microseconds apart
  are two different answers on a filesystem being written to, and the repair would chase its own tail.
