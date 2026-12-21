#!/usr/bin/env python3
"""Drive a running InkVault window: commands, state snapshots and screenshots.

This is the thin half of the development channel whose in-app half is
`crates/app/src/debug_bridge.rs`. Start the app with

    cargo run -p inkvault-app -- --debug-bridge 7420 <vault>

then, from another shell:

    python tools/ux-probe/ux_probe.py state
    python tools/ux-probe/ux_probe.py key cmd-z
    python tools/ux-probe/ux_probe.py wheel --dy -120
    python tools/ux-probe/ux_probe.py type "потмо "
    python tools/ux-probe/ux_probe.py open-in-split notes/second.md
    python tools/ux-probe/ux_probe.py activate-pane 1
    python tools/ux-probe/ux_probe.py close-pane 1
    python tools/ux-probe/ux_probe.py shot target/ux/after-resize.png
    python tools/ux-probe/ux_probe.py watch 2.0            # resize latency, one line per frame
    python tools/ux-probe/ux_probe.py script steps.txt     # `key:…`, `type:…`, `wait:ms`, `state`

Only the standard library is used. Screenshots are taken through `capture.py`, the one
screenshot abstraction: the bridge's `state.window` names the window (pid, title, painted
bounds, scale) and the host's backend — Win32 GDI on Windows, CoreGraphics + `screencapture`
on macOS — turns it into a PNG. This workspace keeps `unsafe_code` to two audited macOS
modules, so the pixels are captured from outside the process on every host.
"""

from __future__ import annotations

import argparse
import json
import os
import socket
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from capture import CaptureError, capture_window  # noqa: E402

DEFAULT_PORT = 7420


# --------------------------------------------------------------------------------------
# The control channel
# --------------------------------------------------------------------------------------


class Bridge:
    def __init__(self, port: int, timeout: float = 4.0) -> None:
        self.port = port
        self.socket = socket.create_connection(("127.0.0.1", port), timeout=timeout)
        self.socket.settimeout(timeout)
        self.reader = self.socket.makefile("rb")

    def send(self, command: dict) -> dict:
        payload = json.dumps(command, ensure_ascii=False).encode("utf-8") + b"\n"
        self.socket.sendall(payload)
        line = self.reader.readline()
        if not line:
            raise SystemExit("the app closed the debug bridge connection")
        return json.loads(line.decode("utf-8"))

    def close(self) -> None:
        try:
            self.reader.close()
        finally:
            self.socket.close()


def command(bridge: Bridge, payload: dict) -> dict:
    answer = bridge.send(payload)
    if not answer.get("ok", False):
        raise SystemExit(f"command failed: {answer.get('error', answer)}")
    return answer


# --------------------------------------------------------------------------------------
# Commands and screenshots
# --------------------------------------------------------------------------------------


def click(bridge: Bridge, x: float, y: float) -> dict:
    """Click a **logical window position** through the bridge's own dispatch path.

    The app's pump dispatches a mouse move, press and release through `Window::dispatch_event`, so
    the click goes through the same hit testing, focus rules and handlers a reader's pointer reaches.
    It works on every host, including macOS, where the previous Windows-only `PostMessage` route was
    unavailable. Coordinates are window logical pixels, the same space the state snapshot reports and
    the same space `resize` and `wheel` use; `minimap.bounds`, `editor.scrollbar_track` and
    `split.panes[i].list_viewport` in the snapshot are painted window rectangles, so a probe can aim
    at them without guessing.
    """
    return command(bridge, {"cmd": "click", "x": float(x), "y": float(y)})


def paste(bridge: Bridge, text: str) -> dict:
    """Paste `text` into the active editor through the same clipboard path the reader uses."""
    return command(bridge, {"cmd": "paste", "text": text})


def drag(bridge: Bridge, from_x: float, from_y: float, to_x: float, to_y: float) -> dict:
    """Drag the left button from one logical window position to another."""
    return command(
        bridge,
        {
            "cmd": "drag",
            "from_x": float(from_x),
            "from_y": float(from_y),
            "to_x": float(to_x),
            "to_y": float(to_y),
        },
    )


def wheel(bridge: Bridge, dx: float, dy: float, x: float | None = None, y: float | None = None) -> dict:
    """Dispatch a wheel event at the active editor's centre, or at `(x, y)` when both are given.

    Aiming at a split pane's `list_viewport` centre from the snapshot is how a probe scrolls an
    inactive pane: the event goes through the window's own hit testing, so it reaches that pane's
    list exactly as a real pointer over it would.
    """
    payload: dict = {"cmd": "wheel", "dx": float(dx), "dy": float(dy)}
    if x is not None and y is not None:
        payload["x"] = float(x)
        payload["y"] = float(y)
    return command(bridge, payload)


def open_in_split(bridge: Bridge, path: str) -> dict:
    """Open a vault-relative path in a new pane of the active tab ("Open in Split" flow)."""
    return command(bridge, {"cmd": "open_in_split", "path": path})


def activate_pane(bridge: Bridge, pane: int) -> dict:
    """Focus pane `pane` (0-based index in the active tab, as `split.panes` reports it)."""
    return command(bridge, {"cmd": "activate_pane", "pane": int(pane)})


def close_pane(bridge: Bridge, pane: int) -> dict:
    """Close pane `pane` (0-based index in the active tab)."""
    return command(bridge, {"cmd": "close_pane", "pane": int(pane)})


def screenshot(bridge: Bridge, path: str) -> dict:
    """Take one screenshot through the unified capture abstraction (`capture.py`).

    The window identity comes from the bridge's own state (`window.pid`, `window.title`,
    `window.bounds`), so the client never guesses which window belongs to this session; the pixel
    capture itself is one interface with a platform backend per host. The result is
    `{path, width, height, backend, window}` on every host; a host that cannot capture raises with
    the OS's own message.
    """
    state = command(bridge, {"cmd": "state"})["state"]
    try:
        return capture_window(state, path)
    except CaptureError as error:
        raise SystemExit(f"shot failed: {error}")


# --------------------------------------------------------------------------------------
# Commands
# --------------------------------------------------------------------------------------


def watch(bridge: Bridge, seconds: float, interval_ms: float) -> None:
    """Poll the state and print the fields a width change is judged by.

    One line per sample: time, frame counter, wrap columns, the width the rows were shaped at, and
    whether the scrollbar exists. A reflow that lags shows up as a run of samples with the old
    columns while the list viewport has already moved; a blinking scrollbar shows up as `None` for a
    sample in the middle of a run of `Some` values.
    """
    started = time.monotonic()
    print("t_ms\tframes\twrap_cols\treadable\tviewport\tscrollbar")
    while (time.monotonic() - started) < seconds:
        state = bridge.send({"cmd": "state"})["state"]
        editor = state["editor"]
        print(
            "{:7.1f}\t{}\t{}\t{:.1f}\t{:.1f}\t{}".format(
                (time.monotonic() - started) * 1000.0,
                state["window"]["frames"],
                editor["wrap_columns"],
                editor["readable_width"],
                editor["list_viewport"]["width"],
                "yes" if editor["scrollbar"] else "no",
            )
        )
        time.sleep(max(interval_ms, 1.0) / 1000.0)


def run_script(bridge: Bridge, path: str) -> None:
    """Run a small step file. Blank lines and `#` comments are skipped."""
    with open(path, encoding="utf-8") as handle:
        for raw in handle:
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            kind, _, value = line.partition(":")
            kind = kind.strip()
            value = value.strip()
            if kind == "type":
                print(command(bridge, {"cmd": "type", "text": value}))
            elif kind == "key":
                print(command(bridge, {"cmd": "key", "stroke": value}))
            elif kind == "wheel":
                # `dx,dy` or `dx,dy,x,y` (the four-value form aims at a window position).
                parts = [float(part or 0) for part in value.split(",")]
                if len(parts) == 2:
                    print(wheel(bridge, parts[0], parts[1]))
                elif len(parts) == 4:
                    print(wheel(bridge, parts[0], parts[1], parts[2], parts[3]))
                else:
                    raise SystemExit(f"wheel step needs dx,dy or dx,dy,x,y in {path}")
            elif kind == "open-in-split":
                print(open_in_split(bridge, value))
            elif kind == "activate-pane":
                print(activate_pane(bridge, int(value)))
            elif kind == "close-pane":
                print(close_pane(bridge, int(value)))
            elif kind == "resize":
                width, height = value.split()
                print(command(bridge, {"cmd": "resize", "width": float(width), "height": float(height)}))
            elif kind == "click":
                x, y = value.split()
                print(json.dumps(click(bridge, float(x), float(y))))
            elif kind == "paste":
                print(json.dumps(paste(bridge, value)))
            elif kind == "drag":
                from_x, from_y, to_x, to_y = value.split()
                print(json.dumps(drag(bridge, float(from_x), float(from_y), float(to_x), float(to_y))))
            elif kind == "wait":
                time.sleep(float(value) / 1000.0)
            elif kind == "state":
                print(json.dumps(command(bridge, {"cmd": "state"})["state"], ensure_ascii=False, indent=2))
            elif kind == "shot":
                print(json.dumps(screenshot(bridge, value)))
            else:
                raise SystemExit(f"unknown step {kind!r} in {path}")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--port", type=int, default=DEFAULT_PORT)
    parser.add_argument("--json", action="store_true", help="print the state as one JSON line")
    sub = parser.add_subparsers(dest="action", required=True)
    sub.add_parser("state")
    type_parser = sub.add_parser("type")
    type_parser.add_argument("text")
    key_parser = sub.add_parser("key")
    key_parser.add_argument("stroke")
    wheel_parser = sub.add_parser("wheel")
    wheel_parser.add_argument("--dx", type=float, default=0.0)
    wheel_parser.add_argument("--dy", type=float, default=0.0)
    wheel_parser.add_argument("--x", type=float, default=None, help="window x to dispatch at (needs --y)")
    wheel_parser.add_argument("--y", type=float, default=None, help="window y to dispatch at (needs --x)")
    open_split_parser = sub.add_parser("open-in-split")
    open_split_parser.add_argument("path", help="vault-relative path of the file to open in a new pane")
    activate_parser = sub.add_parser("activate-pane")
    activate_parser.add_argument("pane", type=int, help="0-based pane index in the active tab")
    close_parser = sub.add_parser("close-pane")
    close_parser.add_argument("pane", type=int, help="0-based pane index in the active tab")
    resize_parser = sub.add_parser("resize")
    resize_parser.add_argument("width", type=float)
    resize_parser.add_argument("height", type=float)
    click_parser = sub.add_parser("click")
    click_parser.add_argument("x", type=float)
    click_parser.add_argument("y", type=float)
    paste_parser = sub.add_parser("paste")
    paste_parser.add_argument("text")
    drag_parser = sub.add_parser("drag")
    drag_parser.add_argument("from_x", type=float)
    drag_parser.add_argument("from_y", type=float)
    drag_parser.add_argument("to_x", type=float)
    drag_parser.add_argument("to_y", type=float)
    shot_parser = sub.add_parser("shot")
    shot_parser.add_argument("path")
    watch_parser = sub.add_parser("watch")
    watch_parser.add_argument("seconds", type=float)
    watch_parser.add_argument("--interval", type=float, default=16.0)
    script_parser = sub.add_parser("script")
    script_parser.add_argument("path")
    sub.add_parser("quit")
    args = parser.parse_args(argv)

    bridge = Bridge(args.port)
    try:
        if args.action == "state":
            state = command(bridge, {"cmd": "state"})["state"]
            if args.json:
                print(json.dumps(state, ensure_ascii=False))
            else:
                print(json.dumps(state, ensure_ascii=False, indent=2))
        elif args.action == "type":
            print(command(bridge, {"cmd": "type", "text": args.text}))
        elif args.action == "key":
            print(command(bridge, {"cmd": "key", "stroke": args.stroke}))
        elif args.action == "wheel":
            if (args.x is None) != (args.y is None):
                raise SystemExit("wheel needs both --x and --y, or neither")
            print(wheel(bridge, args.dx, args.dy, args.x, args.y))
        elif args.action == "open-in-split":
            print(open_in_split(bridge, args.path))
        elif args.action == "activate-pane":
            print(activate_pane(bridge, args.pane))
        elif args.action == "close-pane":
            print(close_pane(bridge, args.pane))
        elif args.action == "resize":
            print(command(bridge, {"cmd": "resize", "width": args.width, "height": args.height}))
        elif args.action == "click":
            print(json.dumps(click(bridge, args.x, args.y)))
        elif args.action == "paste":
            print(json.dumps(paste(bridge, args.text)))
        elif args.action == "drag":
            print(json.dumps(drag(bridge, args.from_x, args.from_y, args.to_x, args.to_y)))
        elif args.action == "shot":
            print(json.dumps(screenshot(bridge, args.path)))
        elif args.action == "watch":
            watch(bridge, args.seconds, args.interval)
        elif args.action == "script":
            run_script(bridge, args.path)
        elif args.action == "quit":
            print(bridge.send({"cmd": "quit"}))
    finally:
        bridge.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
