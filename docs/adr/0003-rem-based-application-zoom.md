# ADR-0003: Rem-based application zoom with source-stable editor anchors

- **Status:** Accepted
- **Date:** 2026-09-04
- **Iteration:** 9
- **Scope:** application UI scaling only; document/source coordinates and persisted logical layout values remain unchanged.

## Context

InkVault had accumulated many fixed `px(...)` shell dimensions while font sizes and several editor metrics were controlled independently. That made a browser/Obsidian-style `Cmd/Ctrl +/-` zoom unsafe: scaling only fonts clips controls, while rewriting every persisted width on every zoom step mixes user preferences with presentation scale. SVG icons also used fixed pixel sizing, so text-only scaling would visibly diverge.

Pinned GPUI 0.2.2 exposes `Window::set_rem_size`; its `rem` lengths are intended for scalable UI dimensions. The editor, however, deliberately keeps source-oriented pixel metrics because virtual row measurement, caret geometry, and text layout already operate in physical `Pixels`.

## Decision

1. Persist one additive `AppSettings::ui_zoom` value, normalized to `0.75..=1.50`, with `1.0` as the backward-compatible default.
2. Set each GPUI window's rem size to `16 px * ui_zoom` on render and immediately when a zoom action is applied.
3. Express shell/chrome geometry and SVG icon sizes in `rems`; keep persisted sizes such as sidebar/minimap width in unscaled logical units and convert them to rem geometry at render time.
4. Keep editor text/layout metrics in pixels, multiplying by the same `ui_zoom`. After a zoom transition, invalidate the virtual projection/row cache and restore the previous logical top source line.
5. Mouse-derived persisted geometry must divide physical pointer coordinates by `ui_zoom` before writing preferences. Zoom therefore never mutates the user's logical sidebar/minimap settings.
6. `Cmd/Ctrl+=`, `Cmd/Ctrl+-`, and `Cmd/Ctrl+0`, plus native View menu actions, are the public controls.

## Consequences

- Text, icons, hit targets, toolbars, panels, modals, tree rows, and other shell geometry move on one scale contract.
- Existing settings files deserialize without a schema bump because `AppSettings` remains serde-defaulted.
- Editor source offsets, revisions, selection ranges, and session line anchors are not scaled or rewritten.
- A few editor paint primitives remain explicit physical pixels where that is semantically intentional (for example a 1 px caret); scalable spacing around those primitives still follows `ui_zoom`/`rem`.
- Future UI code should prefer `rem` for logical chrome dimensions and reserve direct `px` for text-layout/canvas geometry or device-like hairlines.
