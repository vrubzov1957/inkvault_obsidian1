# UX probe

A development-only client for the InkVault debug bridge. It drives the real window — typing, key
chords, clicks and resizes — and reads the state the last painted frame produced. It is not installed
in a release build and is not a reader-facing feature.

The in-app half is `crates/app/src/debug_bridge.rs` (ADR-0169). The client is this directory's
`ux_probe.py`; it uses only the Python standard library.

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
python tools/ux-probe/ux_probe.py resize 1180 820
python tools/ux-probe/ux_probe.py click 640 400
python tools/ux-probe/ux_probe.py shot target/ux/after-resize.png
python tools/ux-probe/ux_probe.py watch 2.0
python tools/ux-probe/ux_probe.py script steps.txt
python tools/ux-probe/ux_probe.py quit
```

- `state` prints the snapshot as readable JSON. `--json state` prints it on one line.
- `type`, `key` and `wheel` go through the window's input handlers; they are not model writes.
  `wheel` dispatches a pixel scroll event at the editor list's centre (positive `dy` moves toward
  the top of the document).
- `click` dispatches a mouse move, press and release at a **logical window position** through
  `Window::dispatch_event`, so it works on every host, including macOS. Aim it at
  `minimap.bounds` or `editor.scrollbar_track` from the state snapshot rather than guessing a pixel.
- `resize` sets the window size in logical pixels.
- `shot` captures the window through Win32 GDI (`PrintWindow`, with a screen `BitBlt` fallback). It is
  implemented for Windows; other hosts explain that the image path is unavailable. The state and
  input channels are portable.
- `watch SECONDS` samples `state` roughly every 16 ms and prints one line per sample; use it for
  reflow latency, a disappearing scrollbar or a minimap row-count blink.
- `script PATH` runs a step file. Blank lines and `#` comments are skipped; the syntax is
  `key: cmd-z`, `type: text`, `wait: 120`, `resize: 1180 820`, `click: 640 400`, `shot: path`,
  `state`.

`quit` asks the app to exit after replying. The `Bridge` class drops its socket on exit.

## What the state contains

The snapshot is deliberately about the painted result, not about the model alone:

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
{"cmd": "wheel", "dx": 0, "dy": -120}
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
frame on this host. Use the state fields for measurements; use `shot` for a human-readable picture
and say in a report when the picture, rather than the state, is the evidence.
