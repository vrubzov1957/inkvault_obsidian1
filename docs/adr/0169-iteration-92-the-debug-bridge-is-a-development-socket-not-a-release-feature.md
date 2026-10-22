# ADR-0169: Iteration 92 — the debug bridge is a development socket, not a release feature

- Status: Accepted
- Date: 2026-10-22

## Context

The resize, minimap and spelling defects in this iteration were hard to report because the only
observable was a human looking at a frame. The reader asked for a small, cheap harness that could
type, press keys, click, resize, read state and take screenshots of the **running** app, and that
would not become a reader-facing feature.

A harness that writes the model directly would prove things the real input path cannot reach. A
harness compiled into release builds would be an attack surface and a second protocol to maintain.

## Decision

**One JSON-line socket, one real input path, and a hard development-only install gate.**

- `crates/app/src/debug_bridge.rs` owns the socket, framing and request queue. `--debug-bridge PORT`
  (or `--debug-bridge=PORT`) installs it; the listener replies with one JSON line per request.
- `crates/app/src/ui/window/debug.rs` applies commands through the reader's own path: text goes
  through the platform input handler, keys through `Window::dispatch_keystroke`, resize through
  `Window::resize`. The driver sends real pointer events through Win32, because GPUI 0.2.2's
  synthetic mouse API is private.
- Commands are `state`, `type`, `key`, `resize`, `click`, `quit`. `state` is a small snapshot of the
  last painted frame, editor width/wrap, scrollbar, minimap row count, Git state and spelling
  records — the quantities a probe has to read to measure latency or a blink.
- The wire vocabulary is closed: unknown commands and fields are errors, not ignored defaults.
- `debug_bridge::install` refuses to run unless `cfg!(debug_assertions)`; a release build parses the
  flag but starts no listener. The flag is not documented as a reader feature.
- `tools/ux-probe/ux_probe.py` is the reference client: standard library only, one `Bridge` class,
  screenshots through Win32 `PrintWindow`.

## Consequences

- A defect can be measured (latency, `None` frames, wrap columns) instead of described by eye.
- The protocol is small but another thing to keep compiling; it lives behind a debug gate and has
  parse tests, including the unknown-field rejection.
- The screenshot client is host-specific on Windows; macOS capture is explicitly not implemented
  there and says so. The state channel remains portable.
