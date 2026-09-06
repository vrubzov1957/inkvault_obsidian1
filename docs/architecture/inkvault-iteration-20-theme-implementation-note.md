# InkVault Iteration 20 — native color-theme implementation note

Iteration 20 applies `inkvault-color-themes-supplement-v1.md` without changing the GPUI foundation or introducing another UI/theme framework.

## Runtime flow

```text
bundled JSON + <config>/themes/*.json
        ↓ serde + schema/color validation
ThemeFamilySpec / ThemeStyleRefinement
        ↓ refine built-in Light/Dark base
ResolvedTheme
        ↓
ThemeRegistry (fallbacks are never removable)
        ↓ ThemeSelection { mode, light, dark }
GlobalTheme + ThemeGeneration
        ↓
semantic GPUI color tokens
```

The thread-local color token adapter is deliberately narrow: it lets the existing single foreground GPUI render tree migrate from compile-time RGB constants to semantic handles without rewriting every call signature in one iteration. `GlobalTheme` remains the authoritative registry/selection state. New stateful theme behavior belongs in `GlobalTheme`, not in the adapter.

## Cache boundary

Markdown source, DisplayMap and search/index state are independent of color theme. The minimap raster texture does bake resolved colors, so its signature includes `ThemeGeneration`; a theme preview re-rasterizes only that derived visual texture.

## User flow

Settings → Appearance lists bundled/local light and dark variants with small palette previews. System/Light/Dark controls decide which configured identity is active. Clicking a variant previews immediately in memory. Apply persists; Cancel or closing Settings restores the committed selection. `Install JSON…` validates and copies a local Theme Family JSON into the application config theme directory. `Reload themes` reparses local files; malformed files produce diagnostics but do not block startup.

## Fullscreen Git-history anchor fix

The Git-history popup no longer derives its x-coordinate from persisted sidebar visibility while editor-focus mode hides that sidebar. Its anchor is computed from the current visible editor origin plus the same toolbar padding/control geometry that places the Git-history button. The y-coordinate likewise derives from the normal topbar versus focus-titlebar guard heights.
