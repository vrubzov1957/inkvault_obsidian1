# UX probe

A development-only client for the InkVault debug bridge. It drives the real window — typing, key
chords, clicks, wheel scrolls, resizes and split panes — and reads the state the last painted frame
produced. It is not installed in a release build and is not a reader-facing feature.

The in-app half is `crates/app/src/debug_bridge.rs` (ADR-0169). The client is this directory's
`ux_probe.py`; screenshots go through `capture.py`, the one screenshot abstraction (ADR-0291). Both
use only the Python standard library.

## Start the app

Build a debug binary, then launch it with the bridge enabled and a vault path:

```bash
cargo run -p inkvault-app -- --debug-bridge 7420 <vault>
```

`--debug-bridge=7420` is accepted too. The port is loopback-only. A release build parses the flag but
`debug_bridge::install` refuses to open the socket.

## Commands

```text
python tools/ux-probe/ux_probe.py state
python tools/ux-probe/ux_probe.py type "потмо "
python tools/ux-probe/ux_probe.py key cmd-z
python tools/ux-probe/ux_probe.py wheel --dy -120
python tools/ux-probe/ux_probe.py wheel --dy -120 --x 980 --y 420
python tools/ux-probe/ux_probe.py resize 1180 820
python tools/ux-probe/ux_probe.py click 640 400
python tools/ux-probe/ux_probe.py paste "two\nlines"
python tools/ux-probe/ux_probe.py drag 420 345 620 345
python tools/ux-probe/ux_probe.py open-in-split notes/second.md
python tools/ux-probe/ux_probe.py activate-pane 1
python tools/ux-probe/ux_probe.py close-pane 1
python tools/ux-probe/ux_probe.py shot target/ux/after-resize.png
python tools/ux-probe/ux_probe.py watch 2.0
python tools/ux-probe/ux_probe.py script steps.txt
python tools/ux-probe/ux_probe.py quit
```

- `state` prints the snapshot as readable JSON. `--json state` prints it on one line.
- `type`, `key` and `wheel` go through the window's input handlers; they are not model writes.
  `wheel` dispatches a pixel scroll event at the editor list's centre (positive `dy` moves toward
  the top of the document). With `--x` and `--y` the event lands at that **logical window
  position** instead — aim at an inactive pane's `split.panes[i].list_viewport` centre to scroll it
  through the same hit testing a real pointer over that pane gets.
- `click` dispatches a mouse move, press and release at a **logical window position** through
  `Window::dispatch_event`, so it works on every host, including macOS. Aim it at
  `minimap.bounds`, `editor.scrollbar_track` or `split.panes[i].list_viewport` from the state
  snapshot rather than guessing a pixel.
- `open-in-split PATH` opens a vault-relative path in a new pane of the active tab through the
  same flow as the file list's **Open in Split** menu. A file already shown in the tab, a locked
  tab, a full split (8 panes) and an unknown path are refused with the flow's own notice as the
  error.
- `activate-pane N` and `close-pane N` take the 0-based pane index of the active tab, exactly as
  `split.panes[i].index` reports it. They call the same `activate_pane_flow` / `close_split_pane`
  the UI calls; closing a locked tab's pane or the last pane is refused.
- `paste "TEXT"` calls the active editor's paste path with a temporary clipboard item and
  restores the previous clipboard afterwards.
- `drag FROM_X FROM_Y TO_X TO_Y` dispatches a mouse move, press, moves with the left button held
  and release at logical window positions (iteration 124). Use it to exercise pointer selection in
  the Spotlight input; `state.spotlight.selection` / `caret` / `drag_anchor` report the result.
- `resize` sets the window size in logical pixels.
- `shot PATH` takes one screenshot through the unified capture abstraction (see below). The result
  is `{path, width, height, backend, window}` on every host.
- `watch SECONDS` samples `state` roughly every 16 ms and prints one line per sample; use it for
  reflow latency, a disappearing scrollbar or a minimap row-count blink.
- `script PATH` runs a step file. Blank lines and `#` comments are skipped; the syntax is
  `key: cmd-z`, `type: text`, `wheel: 0,-120` or `wheel: 0,-120,980,420`, `wait: 120`,
  `resize: 1180 820`, `click: 640 400`, `paste: text`, `drag: 420 345 620 345`,
  `open-in-split: notes/second.md`, `activate-pane: 1`, `close-pane: 1`, `shot: path`, `state`.

`quit` asks the app to exit after replying. The `Bridge` class drops its socket on exit.

## Screenshots: one abstraction, one backend per host

`capture.py` is the single entry point for pixels:

```python
from capture import CaptureError, capture_window

result = capture_window(state, "target/ux/shot.png")
# {"path": ..., "width": 2360, "height": 1640, "backend": "macos-screencapture",
#  "window": {"pid": 12345, "title": "InkVault"}}
```

- The **window identity** comes from the bridge's `state.window` — `pid`, `title`, the painted
  window `bounds` (logical pixels, global screen coordinates) and the display `scale`. A backend
  matches the window by pid first and title second, so it never captures another instance or an
  unrelated window that happens to share the title.
- A **backend** implements `CaptureBackend.capture(target, path)` and its only contract is: write a
  PNG at `path`, or raise `CaptureError` with the reason the host gave. `backend_for_host()` picks
  one by `sys.platform`:

  | Host | Backend | Mechanism |
  |---|---|---|
  | Windows (`win32`) | `WindowsGdiBackend` | `PrintWindow(PW_RENDERFULLCONTENT)` on the pid+title window, screen `BitBlt` fallback, PNG encoded in the module |
  | macOS (`darwin`) | `MacScreenCaptureBackend` | CoreGraphics `CGWindowListCopyWindowInfo` (owner pid, layer 0) through `ctypes`, then `/usr/sbin/screencapture -x -o -l <windowid> -t png`; `-R` rectangle from the CoreGraphics bounds as fallback |
  | anything else | `UnsupportedBackend` | refuses and names the host |

- The shared layer creates the parent directory, calls the backend, then validates what landed
  (PNG signature and IHDR width/height) before returning the uniform answer. The app itself never
  captures: this workspace keeps `unsafe_code` to two audited macOS modules, so pixels are taken
  from outside the process on every host.
- A failure is reported with the OS's own message. On macOS `screencapture` needs **Screen
  Recording** permission for the terminal (System Settings → Privacy & Security → Screen
  Recording); without it it answers `could not create image from window` / `could not create image
  from rect` and the probe says exactly that.

## What the state contains

The snapshot is deliberately about the painted result, not about the model alone:

- `window`: frame counter, `title`, `pid`, painted `bounds` (logical pixels, global screen
  coordinates), `scale`, `active`;
- `split`: the active tab's panes — `active_pane` (index), `pane_count` and `panes[]`, each with
  `index`, `id`, `active`, `path`, `items`, `scroll_top {item, offset}`, `list_viewport`
  (`left`, `right`, `width`, `height`, `top`, `bottom`), the painted `scrollbar_track` and `scrollbar_thumb`
  rectangles, `scrollbar_hovered`, `scrollbar {viewport_height, visible_fraction, progress}`,
  `pointer_rows`, `has_plan`, `player_visible` and `surface` (whether an inactive pane's
  persistent read-only surface exists). The active pane reads the window's own editor list; every
  other pane reads its own `SplitPaneHandle`;
- the viewport width of the last painted frame, the editor viewport width and the width the rows were
  wrapped at;
- the editor scrollbar's visibility, content height, viewport and maximum offset;
- the minimap snapshot's row count and the painted rectangle of its hit surface;
- the editor scrollbar track's painted rectangle, for aiming a synthetic click;
- the Git binary/state and the missing-notice flag;
- the spelling subsystem's dictionary state, pass revision, ranges, applied/departed records and
  suppression count.

A probe that needs a new quantity should add it here and keep the field names stable; the client and
the worklog both read them.

## Protocol

One UTF-8 JSON object per line, one JSON reply per request:

```json
{"cmd": "type", "text": "hello"}
{"cmd": "key", "stroke": "cmd-z"}
{"cmd": "resize", "width": 1180, "height": 820}
{"cmd": "click", "x": 640, "y": 400}
{"cmd": "paste", "text": "two\nlines"}
{"cmd": "drag", "from_x": 420, "from_y": 345, "to_x": 620, "to_y": 345}
{"cmd": "wheel", "dx": 0, "dy": -120}
{"cmd": "wheel", "dx": 0, "dy": -120, "x": 980, "y": 420}
{"cmd": "open_in_split", "path": "notes/second.md"}
{"cmd": "activate_pane", "pane": 1}
{"cmd": "close_pane", "pane": 1}
{"cmd": "state"}
{"cmd": "quit"}
```

The wire vocabulary is closed. An unknown command, an unknown field or a malformed value produces
`{"ok": false, "error": "..."}` rather than being ignored; the parse tests pin the first two. This
matters because a silent typo in a probe would otherwise look like a product defect.

## Release gate

`debug_bridge::install` is guarded by `cfg!(debug_assertions)` and returns without starting a
listener in a release build. Do not remove that gate to make a screenshot easier: the bridge accepts
synthetic input and a loopback socket, and neither belongs in a shipped binary.

## Screenshot caveat

`PrintWindow` is not reliable for every GPU/compositor combination and can return a clipped or stale
frame; on macOS `screencapture` needs Screen Recording permission and fails without it. Use the
state fields for measurements; use `shot` for a human-readable picture and say in a report when the
picture, rather than the state, is the evidence.
