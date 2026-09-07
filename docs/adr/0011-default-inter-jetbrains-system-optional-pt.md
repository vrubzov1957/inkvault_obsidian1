# ADR 0011 — Inter/JetBrains Mono are bundled defaults; PT families are system-optional

- **Status:** Superseded by ADR-0013
- **Date:** 2026-09-07
- **Decision owners:** InkVault maintainers
- **Supersedes:** the bundled-font/default-family portion of handbook §35.2

## Context

Iteration 22 bundled PT Sans, PT Mono, Inter and JetBrains Mono and made the PT families the repository defaults. The current product direction is to use the already-bundled variable Inter face for normal application/editor text and JetBrains Mono for fenced code. PT faces must remain usable when the operating system provides them, but they no longer need to inflate or define a clean installation.

The editor already enforces one edit-mode font size and one edit-mode line height for body, headings and fenced code. The reported apparent code-size mismatch therefore does not justify a second code-size scale; changing the default family is sufficient while preserving the existing metric invariant.

## Decision

- Bundle only Inter Variable (roman/italic) and JetBrains Mono Variable (roman/italic), registered once through GPUI `TextSystem`.
- Repository defaults are Inter for interface/tree/editor and JetBrains Mono for fenced code.
- PT Sans and PT Mono are not synthesized into the selector. They remain selectable through ordinary platform font discovery when installed on the host.
- `AppSettings` moves to schema 2. A schema-1 settings file migrates only the exact former PT defaults to the new defaults. Once schema 2 is persisted, an explicit PT family choice is preserved rather than repeatedly migrated.
- Edit mode continues to use the same font-size and line-height functions for body, heading and code rows. Reading mode may retain semantic presentation scaling.
- No alternate rasterizer, web-font loader or vault-owned font storage is introduced.

## Consequences

A clean install has deterministic Inter/JetBrains typography with fewer embedded font files. Users with PT families installed can still choose them. A host that later removes a selected system font may fall back according to GPUI/platform behavior; InkVault does not package that font merely to preserve a stale system-font choice.

## Validation

- Bundled asset tests enumerate exactly the Inter and JetBrains Mono faces.
- Font-catalog tests prove PT families are absent without discovery and canonicalized when supplied by discovery.
- Settings migration tests prove schema-1 PT defaults migrate once while schema-2 explicit PT choices survive normalization.
- Existing `edit_mode_uses_one_text_metric_for_headings_code_and_body` continues to guard against app-side code-size scaling drift.
