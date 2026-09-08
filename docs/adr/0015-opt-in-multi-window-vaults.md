# ADR 0015 — Opt-in multi-window vaults; ordinary switching stays in-window

- **Status:** Accepted
- **Date:** 2026-09-08
- **Decision owners:** InkVault maintainers
- **Clarifies:** ADR-0002, ADR-0010, ADR-0014
- **Supersedes:** none

## Context

The existing vault manager intentionally replaces the current workspace root when the user switches vaults. This keeps switching fast and preserves one obvious foreground navigation authority. Iteration 26 also needs real multi-window use without turning every vault switch into a new process/window or weakening the per-vault writable-instance lock.

The same iteration tightens the managed Temporary-files contract: the mirror is the application's durable working copy, while export to an attached external source is an explicit, separate operation. A pending external export therefore must not make ordinary navigation or vault switching depend on the original file. At the same time, an actual failure to persist the managed mirror must still fail closed rather than discarding edits.

## Decision

### Multi-window is explicit

Ordinary vault switching continues to replace the current `WorkspaceWindow` in the current native window. The vault manager gains an explicit **Open in New Window** action. That action runs the existing bootstrap/prepare path and creates another `WorkspaceWindow`; it does not clone a live workspace entity, editor model, workers, or mutable vault state.

Each native workspace window owns its own runtime shell, tabs, loaded documents, index/search workers and presentation state. The existing `VaultInstanceLock` remains authoritative, so a second writable window for the exact same vault is rejected instead of creating two write authorities. Multi-window support is therefore cross-vault by default, with same-vault duplication deliberately blocked until a future read-only/shared-authority design is accepted.

Theme definitions/registry remain app-owned, but semantic color tokens are synchronized from each workspace window's vault-owned `ThemeSelection` at render time. Opening or committing a second vault therefore must not make the first workspace permanently adopt the second vault's colors. The existing standalone Settings preview may temporarily preview through the shared registry, but committed workspace rendering returns to each vault's own selection.

The persisted native main-window fullscreen state from ADR-0014 remains app-system state for the primary application window only. Auxiliary vault/error windows start from ordinary centered windowed bounds and neither read nor overwrite that startup restore authority.

### Temporary mirror close is transactional

Removing a managed Temporary-files entry is a close transaction when the mirror is not synchronized. The host presents one centered modal with **Save**, **Don’t Save**, and **Cancel**:

- **Save** first durably flushes the current mirror, then exports to the attached original. For an unsourced mirror it prompts for a destination and proceeds only after a path is chosen and the export succeeds.
- **Don’t Save** is an explicit discard of the managed mirror and relationship metadata; it never deletes an attached external original.
- **Cancel**, a cancelled Save As picker, a mirror-save failure, or an export failure leaves the entry present.

The mirror is removed only after the selected successful terminal action. Live in-memory editor state participates in the close decision even when the last durable mirror fingerprint still looks synchronized. Modal waiting state prevents duplicate commands while an asynchronous save/export is in flight; Don’t Save waits for an already-running private-mirror write to finish before deleting the mirror so that the writer cannot recreate an orphan after discard.

### Temporary vault switching uses mirror durability, not external-source resolution

For managed Temporary files, dirty/conflict/missing state of the **mirror path** does not produce the ordinary-vault “unresolved note state” navigation block. A switch queues a short durable mirror flush. If the mirror was externally replaced/missing inside the private managed cache, the host refreshes the save base and writes the current in-memory source back to that private cache. Attached external originals are not exported as part of switching.

Only an actual inability to persist the private mirror may pause the switch, because continuing then could lose the only current durable working copy. Ordinary vault conflict policy remains unchanged.

For repeated same-process switches, the workspace also keeps a **bounded process-local warm tree snapshot** for recently left vaults. Reopening such a vault may paint that snapshot immediately instead of synchronously rescanning the full directory before first frame. The snapshot is latency-only state: after the new watcher is installed, InkVault performs an eager background full reconcile and filesystem truth replaces the warm snapshot. The cache is neither persisted into the vault nor allowed to bypass the per-vault instance lock.

## Consequences

- Users can keep multiple different vaults in separate native windows without changing the fast same-window switch behavior.
- Same-vault duplicate writable windows remain intentionally unsupported and protected by the existing lock.
- Closing a dirty Temporary entry has one explicit data-loss boundary and no hidden original-file writes.
- Temporary-vault switching no longer blocks on source conflicts that are irrelevant to the private mirror authority.
- Repeated in-process vault switches can paint from a bounded warm tree snapshot while an eager reconcile revalidates filesystem truth in the background.
- External export remains user-intent driven and independent from autosave/vault navigation.

## Validation

- Source tests cover empty navigation flows and recent-vault removal semantics.
- Source audit requires the explicit new-window/reveal/remove vault-manager menu and the three-way Temporary close modal.
- macOS smoke must cover two different vault windows, same-vault lock rejection, Save/Don’t Save/Cancel, Save As cancellation, export failure, and fast Temporary-to-normal vault switching.
