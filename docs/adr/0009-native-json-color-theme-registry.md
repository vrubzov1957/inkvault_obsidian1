# ADR 0009 — App-owned native JSON color theme registry

- **Status:** Accepted
- **Date:** 2026-09-06
- **Decision owners:** InkVault maintainers
- **Supersedes/clarifies:** the old single `theme = system|light|dark` setting; it does **not** supersede the prohibition on arbitrary CSS execution.

## Context

InkVault now needs multiple transferable color schemes, live preview, local theme-file installation and system-aware light/dark selection. The existing single string setting expresses only appearance mode and cannot identify multiple themes. The UI is GPUI 0.2.2 and the foundation intentionally avoids a second component/CSS runtime.

The focused research in `docs/architecture/inkvault-color-themes-supplement-v1.md` recommends the Zed architectural pattern: data-only Theme Family JSON, semantic tokens, a small registry owned by the app, resolved immutable runtime colors, and separate appearance mode versus light/dark theme identities.

## Decision

InkVault owns a small `crates/app/src/theme/` subsystem.

- Native theme families are schema-versioned JSON parsed with the workspace's existing `serde` / `serde_json` dependencies.
- Persistent colors accept `#RRGGBB` and `#RRGGBBAA`; GPUI color types are runtime-only.
- `ThemeRegistry` always contains emergency built-in Light/Dark fallbacks and then registers bundled and local user themes.
- A user theme is a partial refinement over the built-in base matching its declared appearance. No user-theme inheritance graph exists in v1.
- `GlobalTheme` is foreground-owned GPUI global state. Visible UI consumes semantic tokens; a color-only switch repaints and must not rebuild Markdown source/projection/search state.
- Settings become `ThemeSelection { mode, light, dark }`. Legacy string settings migrate in place (`"dark"` remains dark mode).
- User files live in `<config_dir>/themes/*.json`, outside vaults and `.obsidian`.
- Malformed, unsupported or duplicate user themes are isolated with diagnostics; startup continues with built-in fallback.
- Theme selector changes are preview-only until Apply; Cancel/window close restores the committed theme. Explicit Reload is sufficient for v1; no file watcher is added.
- Color themes tint icons through semantic icon roles. Replacing SVG glyphs remains a separate future IconTheme subsystem.
- Obsidian `theme.css` is never executed. Any later Obsidian/Zed import is one-shot conversion into the native JSON format.

The previous dark InkVault palette is preserved exactly as the emergency fallback and as the portable built-in JSON variant `InkVault Classic Dark`.

## Alternatives rejected

- `gpui-component::ThemeRegistry` only for theming: rejected because it imports a much broader UI/component dependency graph and would couple the foundation to another GPUI stack/version line.
- `gpui-themes` / broader GPUI toolkit: rejected for the same scope/coupling reason.
- Zed theme crate/schema as a runtime dependency: rejected; Zed remains a design reference and possible future import source.
- Obsidian CSS runtime: rejected because correct compatibility requires CSS parsing/cascade/selectors/layout semantics and a DOM-like styling surface.

## Consequences

### Positive

- Small dependency-neutral implementation suitable for a 1–2 person team.
- Theme files are portable ordinary data and safe to validate before installation.
- New UI tokens can fall back to the built-in appearance without breaking older themes.
- Live switching does not touch vault/index/source identity.

### Costs / constraints

- First-party visible UI must continue migrating raw application colors to stable semantic roles instead of adding component-specific hex literals.
- Theme schema evolution is now an external compatibility contract and requires versioned handling.
- A cached visual artifact that bakes colors must include theme generation in its cache key (the minimap texture does this in iteration 20).

## Validation

- Built-in JSON variants parse with no diagnostics.
- Portable Classic Dark resolves to the same runtime palette as the hard fallback.
- Invalid schema/color data is rejected without removing fallback themes.
- Missing selected names resolve to the matching built-in appearance.
- Native compile/test/clippy must be run on the pinned Rust 1.98.0 toolchain before release.

## Iteration 25 vault-selection ownership amendment

ADR-0014 keeps this ADR's theme **definitions**, validation and `GlobalTheme` runtime registry
application-owned, but moves the committed theme **selection** for an opened workspace into that
vault's presentation snapshot. `AppSettings.theme` remains the compatibility/new-vault fallback and
landing-window selection; bootstrap resolves the vault selection before the workspace's first paint.
No theme JSON/CSS definition is copied into `.inkvault`.
