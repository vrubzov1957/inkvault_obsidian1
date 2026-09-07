# InkVault Iteration 25 — target-host bug analysis and state/language/tree note

**Date:** 2026-09-08  
**Baseline:** Iteration 24 result + target-host `it24_logs.md` / menu screenshot supplied for Iteration 25.  
**Constitution:** foundation handbook + accepted ADRs through ADR-0014.

## 1. Evidence from the Iteration-24 target-host run

The application test binary completed 118/118 tests. Core completed 33/35: both failures compared a canonical macOS temporary path (`/private/var/folders/...`) with the non-canonical spelling returned by the temporary-directory handle (`/var/folders/...`). The production external-workspace code canonicalizes the original path intentionally so external identity remains stable. The correct repair is therefore to canonicalize the expected path in those two tests, not to weaken production canonicalization.

The compiler also reported `WorkspaceBlockFocus::is_active` as dead code. Iteration 25 uses that query in the real Editor-focus render path rather than suppressing the warning.

The future-incompatibility warning for transitive `block 0.1.6` / `proc-macro-error2 2.0.1` is dependency-upstream evidence, not a failing InkVault test. It should be reviewed separately with `cargo report future-incompatibilities --id 1`; this iteration does not replace pinned GPUI or unrelated transitive crates merely to silence a future warning.

## 2. Inline-title rename root cause

Iteration 24 mixed a visual title constraint with filesystem mutation: the header commit path truncated the edited stem to a fixed character count before it entered the normal rename operation. That explains the observed permanently shortened filename. A second problem then amplified it: watcher/full reconciliation may assign a fresh scan-local `FileId` to the renamed relative path, while tabs/loaded documents could retain the pre-rename id. After switching away, navigation could therefore point at an id absent from the new tree.

Iteration 25 removes destructive filename truncation entirely. The virtual title still clips to its available row like editor content, but the stored filename is always the full validated edit. Reconciliation remaps scan-local ids by durable relative path and explicitly bridges `VaultDelta::Renamed` from the previous id to the new tree id before replacing the snapshot. The title remains a virtual first row, not Markdown source.

## 3. Context-menu placement

The document menu was effectively positioned from the trigger without considering the live window right/bottom edges. The supplied screenshot shows the right half outside the drawable area. Iteration 25 computes the popup width/estimated height, uses the live `window.viewport_size()`, opens document menus inward from the top-right trigger, and clamps both axes with an edge inset. The same bounded placement path is shared by editor/tree/document menus.

## 4. Typography rollback without metric rollback

The product decision changes back to bundled PT Sans/PT Mono defaults. That does **not** roll back the editor metric invariant introduced earlier: edit-mode body/headings/code still share one editor size and line-height policy. Inter and JetBrains Mono stay embedded as selectable alternatives. Two explicit editor presets make the common PT combinations one click instead of encoding hidden size adjustments.

## 5. State ownership spike

The requested state falls into two persistence domains:

- **vault-local:** selected theme preset, typography, sidebar visibility, focused-editor restore path, per-document source language and manual tree order;
- **installation/window-local:** real native window fullscreen + restore bounds.

Putting native fullscreen into vault metadata would make switching content change OS window state. Putting theme/sidebar/focus into one global settings file causes one vault to flash or inherit another vault's composition. ADR-0014 therefore formalizes the split. A vault with no presentation record starts from product defaults (normal sidebar visible; managed Temporary-files sidebar hidden) rather than inheriting presentation from the previously opened vault. Bootstrap resolves that presentation before first paint, including in-window vault switching. Native fullscreen is read from a tiny SQLite system-state record before main-window creation.

The GPUI 0.2.2 API surface was checked against the pinned primary documentation before using the window-state behavior: `WindowBounds` exposes `Windowed`, `Maximized` and `Fullscreen`, and `Window::on_window_should_close` is the close hook used for the durable snapshot.

## 6. Original source language over opaque mirrors

Temporary files deliberately keep opaque `.md` mirror filenames, so mirror extension cannot be used as syntax authority. External-session schema 3 records a `DocumentLanguage` derived from the attached original path and mirrors it into vault metadata. Unknown/no extension defaults to Markdown, known plain-text extensions disable Markdown/syntax presentation, and known code extensions use a canonical language id.

The editor keeps one source/document model. Non-Markdown language changes projection/presentation only: source lines remain source lines; whole-document code uses the existing code family and visible-row syntax highlighter rather than manufacturing Markdown fences.

## 7. Manual tree ordering

Manual order is a vault presentation rank, not a filesystem move. A first same-parent drag seeds the full deterministic tree order and switches the session sort to Manual. Folder hierarchy stays authoritative. Cross-parent drop is rejected with guidance to the existing Move operation. New created paths are placed after the active sibling when possible. Rank metadata follows rename/move/delete path rewrites.

A small pure reorder helper makes a drop mean “insert before this target” consistently in both drag directions; this avoids direction-dependent off-by-one behavior after removing the source item.
