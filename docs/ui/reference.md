# UI reference contract — `ink-ref.png`

Bootstrap v1 follows the supplied Obsidian reference composition without copying Obsidian brand assets. The source reference is committed at `docs/ui/ink-ref.png`.

Reference image: 2048×1348 px. At the apparent Retina-like scale of the screenshot, the useful layout proportions map closely to:

- 48 pt activity rail;
- ~360 pt file/search sidebar;
- 48 pt top tab strip;
- 24 pt bottom status strip;
- editor gutter around 64–72 pt;
- readable document column capped near 900–920 pt.

Visual intent:

- dark native desktop workspace with a real macOS title bar/traffic lights;
- narrow activity rail at far left;
- dense file tree beside it;
- tab strip across the editor area;
- main editor taking the remaining width;
- restrained 1 px separators and low-contrast selection surfaces;
- chrome text around 13–15 px and document text around 17–18 px;
- headings materially larger than body text;
- vivid pink accent for revealed Markdown/emphasis and blue for link/heading accents;
- bottom status strip around 24 px.

The handbook's architectural min/max sidebar bounds remain 180–480 pt. For the supplied reference, bootstrap v1 deliberately chooses a **360 pt default** instead of the handbook's older 280 pt visual default. This is a presentation tuning change, not a subsystem/ownership change. Geometry and palette tokens live in `crates/app/src/ui/sidebar.rs`, `editor.rs`, and `shell.rs` so later pixel tuning cannot leak into domain code.
