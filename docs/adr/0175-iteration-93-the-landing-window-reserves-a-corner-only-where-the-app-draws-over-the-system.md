# ADR-0175: Iteration 93 — the landing window reserves a corner only where the app draws over the system's own controls

- Status: Accepted
- Date: 2026-10-22

## Context

The landing window (vault chooser) reserved a macOS traffic-light strip in both of its columns: 66 px
for the sidebar heading and 70 px for the main column, unconditionally. On macOS windowed those are
the pixels `bootstrap.rs` puts the three lights at (`(16, 16)`), so the reservation is what keeps the
heading from sitting under them.

On Windows the lights are not there: gpui creates the window without `WS_CAPTION` and the caption
cluster is drawn by the app at the top **right**, so the reserved strip was empty space. In macOS
fullscreen the lights are hidden in the system bar and the window starts at the display's own top, so
the reservation was empty space there too. The reader reported both.

Linux has not been tested on this host. gpui's Linux window takes the same undecorated path as
Windows, and a Wayland/GNOME environment does not put controls over the client area, so it answers
the same as Windows and is stated as untested rather than as measured.

## Decision

**One pure function decides the inset from `(arrangement, fullscreen)`, and the landing window asks it.**

- `chrome_helpers::window_chrome_top_inset()` returns `MacosTrafficLights` on macOS and
  `NoReservedCorner` everywhere else — one `cfg` site, so a platform added later has one place to
  answer rather than a `#[cfg]` per renderer.
- `landing_top_insets(arrangement, fullscreen)` answers 66/70 for windowed macOS and 0/0 otherwise.
  It is a named pair (`LandingTopInsets { sidebar, main }`) so a call site cannot swap the two
  numbers.
- `landing.rs` calls it once per frame with the window's own `is_fullscreen()`, so the strip
  disappears the moment the reader enters fullscreen and returns when they leave it — no restart, no
  setting.

## Consequences

- Windows and Linux get the full top of the landing window back; macOS windowed is unchanged; macOS
  fullscreen gives up the strip with the lights that were under it.
- The decision is a pure function with a test on both arms and on the fullscreen transition, so a
  future platform change is a one-line answer rather than a layout surprise.
- Linux is documented as untested rather than guessed at; if a Linux desktop is measured to place
  controls over the client area, the function grows an arm rather than the renderer growing a
  conditional.
