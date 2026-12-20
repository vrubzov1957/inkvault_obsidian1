# ADR-0291: Iteration 123 — the debug bridge reports split panes and screenshots share one abstraction

- Status: Accepted
- Date: 2026-12-20
- **Supersedes:** the screenshot clauses of ADR-0169, quoted so the replaced rule cannot be
  mistaken for the current one: "`tools/ux-probe/ux_probe.py` is the reference client: standard
  library only, one `Bridge` class, screenshots through Win32 `PrintWindow`." and
  "The screenshot client is host-specific on Windows; macOS capture is explicitly not implemented
  there and says so. The state channel remains portable." The development-only socket, the closed
  wire vocabulary and the hard `cfg!(debug_assertions)` install gate of ADR-0169 are unchanged.

## Context

The split-pane follow-up gave every inactive pane its own editor model, list and scrollbar, but the
development harness could not see any of it: the state snapshot had no pane fields, a probe had no
command to open a split, and a wheel command could only aim at the active editor's centre. The
reader asked for split-pane state and split commands so the layout can be measured live.

The screenshot path had the opposite problem. Developers already drove screenshots and input on
both macOS and Windows, but the code was not one mechanism: Win32 GDI lived inside `ux_probe.py`
and `shot` refused every other host with a message telling the caller to run `screencapture`
by hand. That is two mechanisms and no abstraction, so a caller had to know the host to use it.
The reader asked for one abstraction with the platform-specific mechanisms behind it.

The workspace keeps `unsafe_code` to two audited macOS modules, so the app cannot own pixel capture;
the driver has to take the picture from outside the process.

## Decision

**One bridge identity, one pane snapshot, one screenshot interface, one backend per host.**

- **D1 — the bridge owns identity, the driver owns pixels.** `state.window` now reports `title`
  (`InkVault`, the title the workspace sets every frame), `pid`, the painted window `bounds` in
  logical global pixels, `scale` and `active`. These are sampled on every `WorkspaceWindow::render`,
  so the identity exists even while the landing page is showing and no editor surface has painted.
  The bridge module doc no longer claims to "answer the window rectangle" without doing so.
- **D2 — the snapshot reports the painted panes.** `state.split` has `active_pane`, `pane_count`
  and `panes[]`; each pane reports `index`, `id`, `active`, `path`, `items`, `scroll_top`,
  `list_viewport`, painted `scrollbar_track` / `scrollbar_thumb` rectangles, `scrollbar_hovered`,
  `scrollbar` metrics, `pointer_rows`, `has_plan`, `player_visible` and `surface`. The active pane's
  numbers come from the window's own editor list; every other pane's come from its
  `SplitPaneHandle`. A probe therefore reads the same state a wheel event or a click acts on.
- **D3 — split commands use the reader's own flows.** `open_in_split {path}` resolves the
  vault-relative path and calls `open_file_in_split` (the file list's "Open in Split" handler);
  `activate_pane {pane}` calls `activate_pane_flow`; `close_pane {pane}` calls `close_split_pane`.
  `pane` is the 0-based index `state.split.panes[i].index` reports. Refusals carry the flow's own
  notice as the error. `wheel` keeps its centre-of-editor default and accepts optional `x`/`y` to
  dispatch at a window position — how a probe scrolls an inactive pane through the same hit testing
  a real pointer gets. The closed wire vocabulary rejects a half-aimed wheel and unknown fields.
- **D4 — one screenshot abstraction.** `tools/ux-probe/capture.py` is the only pixel entry point:
  `capture_window(state, path)` reads `WindowTarget.from_state(state)`, asks `backend_for_host()`
  for a backend and validates the PNG that landed (signature and IHDR width/height) before
  returning the uniform `{path, width, height, backend, window}` answer. A backend implements
  `CaptureBackend.capture(target, path)` and its only contract is: write a PNG or raise
  `CaptureError` with the reason the host gave. `WindowsGdiBackend` uses `PrintWindow` with a screen
  `BitBlt` fallback and encodes the PNG in the module; `MacScreenCaptureBackend` finds the window
  with CoreGraphics `CGWindowListCopyWindowInfo` through `ctypes` and runs
  `/usr/sbin/screencapture -x -o -l <windowid> -t png`, with a `-R` rectangle fallback;
  `UnsupportedBackend` refuses and names the host. `ux_probe.py` owns no platform capture code —
  its `shot` command and `script` step both call `capture_window`.
- **D5 — match by pid first, title second.** The Windows backend checks the pid from
  `GetWindowThreadProcessId` as well as the exact title. The macOS backend filters on the owner
  pid and layer 0. This is not cosmetic: on a host without Screen Recording permission
  `CGWindowListCopyWindowInfo` hides window titles, so title-only matching cannot find the window;
  pid matching did find the live app's window (number 15379, owner pid 26962, layer 0, bounds
  matching the bridge's `window.bounds` exactly).
- **D6 — a failed screenshot says why.** A backend never writes a placeholder or an empty file;
  the OS message is surfaced verbatim with a hint about macOS Screen Recording permission. This
  host cannot capture (`could not create image from window` / `from rect`), and the report says so
  rather than claiming a picture exists.

## Consequences

- The split-pane follow-up is now verifiable in a live window: wheel scroll on an inactive pane,
  per-pane scrollbars, click activation and scroll preservation across switches were measured on
  macOS on 2026-12-20 with an isolated `HOME`, a fresh vault and the debug bridge.
- A caller of `shot` no longer branches on `sys.platform`; adding a host means adding one backend
  class, not rewriting the client. The app's `unsafe_code` boundary is untouched.
- `state.window` fields are additive, so older probes that only read `window.frames` still work;
  the closed wire vocabulary still turns a typo into an error instead of a default.
- Audit guard PY123H pins the bridge commands, the pane snapshot, the single capture entry point
  and the absence of platform capture code in the client.

## Live evidence

With two 242-item notes in a two-pane tab: wheel at the active pane's centre moved only that pane
(scroll top 0 → item 11, offset 2.0); wheel at the inactive pane's centre moved only that pane
(0 → 11, 2.0); `activate_pane` in both directions kept both panes at 11/2.0; a click on the
inactive pane activated it and kept the scroll; a wheel over the now-inactive pane moved it 11 → 17
while the active pane stayed at 11; `close_pane` left one pane; duplicate-path, missing-path,
out-of-range-pane, last-pane, half-aimed-wheel and unknown-command requests each returned an error.
Raw samples: `tmp/iter123-split-samples.json` (copied from the isolated lab directory).
