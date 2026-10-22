# ADR-0178: Iteration 94 — the default appearance is a schema migration, not a first-run flag

- Status: Accepted
- Date: 2026-10-23

## Context

The reader asked for the light default to stay as it is and the dark default to become
**Horizon Dark**. The light default (`InkVault Light`) already was the classic light, so only the dark
name changes — but changing a default is not a one-line edit in a file that persists its own state.

`ThemeSelection::default()` names the appearances a **fresh** profile starts on. A settings file
written by any earlier build already contains the *previous* default spelled out
(`"dark": "InkVault Classic Dark"`), because the default was written at first save. So there are two
readers to serve and no field that tells them apart:

- one who never touched the theme, and should follow the new default;
- one who deliberately chose the old default, and should keep it.

The file cannot distinguish them. `schema` is the only evidence available, and it records *when* the
file was written, not *why*.

## Decision

**Bump `APP_SETTINGS_SCHEMA` to 14 and migrate exactly the old default name, once.**

- `DEFAULT_DARK_APPEARANCE`, `DEFAULT_LIGHT_APPEARANCE` and `PREVIOUS_DEFAULT_DARK_APPEARANCE` are
  named constants, so `ThemeSelection::default()` and the migration are two ends of one fact rather
  than two string literals that can drift.
- `normalize` migrates `InkVault Classic Dark` to the new default **only while `schema <= 13`**. This
  is the same rule the font, Read Aloud and schema-2 migrations already follow: a value equal to the
  old default is the only one that cannot be told apart from "never chose", and it is the only one
  touched.
- A reader who deliberately chose Classic Dark is migrated with everyone else, and picks it again in
  one click — after which it sticks, because `normalize` only runs for an older schema.

## Consequences

- A fresh profile, and every profile that never chose a dark appearance, now resolves to
  `InkVault Light` / `Horizon Dark` in both `System` and explicit modes.
- One deliberate choice is lost, once, for the class of readers who had chosen the previous default
  on purpose. The alternative — a "has the reader ever opened the theme picker" flag — would be a new
  persisted field invented to answer a question the file already answers badly, and it would still be
  wrong for anyone who opened the picker and closed it.
- The migration is bounded by schema, so it cannot run twice and cannot undo a later choice. Three
  tests pin the three cases: a fresh profile, the previous default migrated, and a deliberate re-pick
  that survives.
