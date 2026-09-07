# ADR 0013 — Restore bundled PT defaults and keep Inter/JetBrains as built-in alternatives

- **Status:** Accepted
- **Date:** 2026-09-08
- **Decision owners:** InkVault maintainers
- **Supersedes:** ADR-0011's bundled-font/default-family decision

## Context

Iteration 24 removed PT Sans/PT Mono from the embedded pack and migrated the clean-install defaults to Inter/JetBrains Mono. Target-host review after that iteration explicitly reversed this product choice: the PT families must again ship with InkVault and be the normal editor defaults, while Inter/JetBrains Mono remain available rather than being removed.

The existing editor metric contract is still valid. Edit mode intentionally uses one logical editor size/line-height across body, headings and code; the code family may be monospace without receiving an independent visual scale.

## Decision

- Bundle PT Sans (Regular/Bold/Italic/BoldItalic) and PT Mono (Regular) again, alongside the existing Inter Variable and JetBrains Mono Variable faces.
- Defaults are `PT Sans` for application/tree/editor text and `PT Mono` for code.
- `AppSettings` schema advances to 3. Migration from schema 2 rewrites only the exact Iteration-24 default quartet (`Inter`, `Inter`, `Inter`, `JetBrains Mono`) to the restored PT defaults. Mixed/custom choices remain untouched.
- Installed-font discovery remains additive; system-installed PT/Inter/JetBrains/other families are still selectable through the same catalog.
- Editor font settings expose two explicit presets:
  - **Default:** PT Sans editor + PT Mono code;
  - **Code-like:** PT Mono editor + PT Mono code.
- Presets affect family selection only. They do not introduce a second code font-size multiplier, separate code line height, alternate rasterizer or web-font path.

## Consequences

Clean installs reproduce the requested PT typography without relying on host font installation. Users who preferred Iteration-24 typography can select Inter/JetBrains Mono from the same built-in catalog. Existing custom settings are not silently overwritten by the schema migration.

## Validation

- Embedded-font tests require all four families and non-empty SFNT payloads.
- Manifest bytes/hashes are checked against the restored repository assets.
- Settings migration tests cover exact schema-2 default migration and preservation of mixed custom selections.
- Settings-source audit requires both Default and Code-like preset controls.
- `edit_mode_uses_one_text_metric_for_headings_code_and_body` remains the guard against application-side code-size drift.
