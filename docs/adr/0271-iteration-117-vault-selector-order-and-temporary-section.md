# ADR-0271: the vault selector orders by persisted opening time and separates the temporary vault

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 7; the reader's second "3 — фича")

## Context

The vault switcher built its list from `recent_vaults`, prepending the current vault when it was not
there yet, and appending the managed temporary workspace as one more row. `recent_vaults` is
maintained newest-first by `remember_vault`, but that order is a convention of its writers rather than
a stored fact: nothing records *when* a vault was opened, so the selector cannot state "most recent
first" independently of the vector, and a future writer that appends would change the visible order.

The temporary workspace is not a vault the reader keeps. It is a mirror InkVault manages, and showing
it flush with ordinary vaults blurs that distinction. The two bottom actions already had a rule above
them; the temporary row did not have a section of its own.

## Decision

**Persist `vault_last_opened_unix_ms` in `AppSettings`.** `remember_vault` writes the current time for
the path it remembers, in addition to moving it to the front of `recent_vaults`. The field is
serde-default and additive: a settings file written before this iteration has no map, and the selector
falls back to the vector's order.

**Order with a pure helper.** `ordered_vault_entries(active, recent, opened)` returns the active vault
first and the remaining known vaults sorted by timestamp descending. A path with no timestamp keeps its
`recent_vaults` position, and the sort is stable. The active vault is first even with no stamp: it is
the vault opened last by definition, and a missing entry must not push it under an older one.

**Give the temporary workspace its own section.** Normal entries exclude the temporary root. When it
matches the filter, it is drawn below its own full-width rule; the existing rule before "Open folder as
Vault" and "Open vault manager" stays in place. A query that hides every normal vault but matches
"Temporary files" shows the temp row without a leading rule, because there is no normal section above
it.

## Alternatives

- **Sort `recent_vaults` on write and keep the selector reading it directly.** Rejected as the whole
  fix: the vector's order is already newest-first, so this changes nothing visible and leaves the
  selector unable to state the date. The timestamp is the fact the request asks about.
- **Store the timestamp in the vault's own metadata.** Rejected: the selector also lists vaults whose
  metadata has not been read yet (the launcher list is a settings-level concept), and a folder may be
  unreachable. The last time *this application* opened a path is settings-level history.
- **Put the temporary row in the normal list but styled differently.** Rejected: the reader asked for
  a horizontal separation, and a rule is the app's existing section separator.

## Consequences

- The selector's normal list is newest-first by a stored fact; a missing timestamp degrades to the old
  order rather than dropping the vault.
- The temporary workspace is visibly a separate kind of place, and the bottom actions stay under their
  own rule.
- `AppSettings` gains one additive field; no schema bump is needed, and a legacy file loads with an
  empty map.
- Tests: `vault_entries_are_newest_first_with_the_active_vault_at_the_top`,
  `vault_entries_without_timestamps_keep_the_recent_order` and the core settings tests for the stamp
  and the legacy default.
