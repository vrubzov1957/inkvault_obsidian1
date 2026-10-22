# ADR-0179: Iteration 94 — the top bar asks one function what the system's corner owns

- Status: Accepted
- Date: 2026-10-23

## Context

ADR-0175 fixed the **landing** window's top inset: a vertical strip that belonged to the macOS traffic
lights, reserved on every platform and in every mode. The workspace top bar reserves the same corner,
but it asks a different question — not *where does the first row start* but *what does the system's
own chrome own, horizontally, and does the bar need a native drag handle there* — and iteration 93
left that question answered by two `#[cfg]` blocks inside `render_topbar` plus a constant:

- `#[cfg(not(target_os = "windows"))]`: a 76 px `drag_pad` child, **unconditionally**, so native
  macOS fullscreen reserved 76 px of nothing in front of the vault selector. Native fullscreen has no
  traffic lights and no title bar, and a fullscreen window cannot be dragged, so there was nothing for
  the strip to be.
- `#[cfg(not(target_os = "windows"))]` again, in focus mode: `controls.pl(76px)`, the same 76 px as
  clearance for controls the bar was not drawing over.
- `#[cfg(target_os = "windows")]`: 8 px padding plus a 12 px drag pad.

The reader reported the fullscreen strip, and iteration 93's attempt did not remove it because the
answer lived in three places and only one of them was reachable from a `fullscreen` question.

## Decision

**One function answers the corner for every platform and every mode, and the renderer has no `#[cfg]`
left.**

`chrome_helpers::topbar_lead(fullscreen) -> TopbarLead`, called once per frame from the window's own
`is_fullscreen()`. Four fields, because three different things live in that corner and they do not
coincide:

- `pad` — a **native drag region**, a leaf the window manager answers `HTCAPTION` for. A leaf, never a
  container: a drag region that *contains* a button wins the non-client hit test over it and the
  button stops answering (ADR-0054). `pad_id` is named even when `pad` is zero, so a call site cannot
  invent a second id for the same strip.
- `padding` — the bar's own inset, used where there is no pad so the first control is not flush
  against the window edge.
- `clearance` — space the system's controls own, which the controls row must leave **when the left
  chrome is hidden** (editor focus mode). It is 76 px on windowed macOS and zero everywhere else:
  Windows' 12 px pad is a drag handle, not clearance, and Linux draws no controls over the app's
  pixels.

| | `pad` | `padding` | `clearance` |
|---|---|---|---|
| macOS windowed | 76 | 0 | 76 |
| macOS fullscreen | 0 | 8 | 0 |
| Windows (either) | 12 | 8 | 0 |
| Linux (either) | 76 | 0 | 76 |

## Consequences

- Native macOS fullscreen loses the strip on the frame the transition ends, and gets it back when the
  reader leaves — no restart, no setting.
- Windowed macOS, Windows and Linux are unchanged: the numbers were moved, not chosen.
- A platform added later has one place to answer instead of a `#[cfg]` per renderer. A Linux desktop
  that is *measured* to place controls over the client area grows an arm in the function rather than a
  conditional in the paint.
- `MacosTrafficLights` is `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]`, because a
  Windows build never constructs it — the packaging warning the reader reported. The variant stays:
  the alternative is a type whose shape depends on the host, and the audit's platform guards read it.
