# ADR-0280: a transform notice is host text, not guest free text

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 119 (item 1)

## Context

The transform ABI lets the guest return a human-readable `summary` (`"Partial cleanup: 2 source
edit(s)"`). The host pasted that string into a translated frame: `"{label} · one Undo step"`. In the
Russian UI this rendered as English summary + Russian tail, and the tail claimed a single undo step
the reader neither asked for nor needed. The same guest summary was the preview title and the
no-change notice.

## Decision

**User-facing transform chrome is built from host-owned message ids and host data.**

- Applying a transform announces `Plugin transform applied · {count} edit(s)`, where the count comes
  from the validated plan.
- A plan with no edits announces the host's `Plugin transform found no changes`.
- The preview title is the host's `Plugin transform preview`; the source line under it keeps the
  plugin id, command id and edit count as technical facts.
- The guest summary remains in the ABI and in the plan for diagnostics, but no notice or heading
  paints it.

## Consequences

- The alert is one language and one sentence, and the undo tail is gone.
- A plugin that wants a localized sentence must expose a stable code the host can translate; free
  text from a guest is not a UI string.
- The two message ids removed from the Russian catalog (`Plugin transform`, `{label} · one Undo
  step`) are dead by construction, so the i18n coverage check still passes.
