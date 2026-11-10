#!/usr/bin/env python3
"""Drive a running InkVault window: commands, state snapshots and screenshots.

This is the thin half of the development channel whose in-app half is
`crates/app/src/debug_bridge.rs`. Start the app with

    cargo run -p inkvault-app -- --debug-bridge 7420 <vault>

then, from another shell:

    python tools/ux-probe/ux_probe.py state
    python tools/ux-probe/ux_probe.py key cmd-z
    python tools/ux-probe/ux_probe.py type "потмо "
    python tools/ux-probe/ux_probe.py shot target/ux/after-resize.png
    python tools/ux-probe/ux_probe.py watch 2.0            # resize latency, one line per frame
    python tools/ux-probe/ux_probe.py script steps.txt     # `key:…`, `type:…`, `wait:ms`, `state`

Only the standard library is used. Screenshots go through Win32 GDI (`PrintWindow`, then a screen
`BitBlt` when the window does not answer with pixels), which is the one thing the app itself cannot
do: this workspace keeps `unsafe_code` to two audited macOS modules, so the pixels are captured from
outside the process. On a host that is not Windows `shot` explains itself instead of pretending.
"""

from __future__ import annotations

import argparse
import json
import socket
import struct
import sys
import time
import zlib

DEFAULT_PORT = 7420
WINDOW_TITLE = "InkVault"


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
# Screenshots (Windows GDI)
# --------------------------------------------------------------------------------------


def _windows_window():
    """(hwnd, rect) of the InkVault window owned by this session, or None."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    found: list[int] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _param):  # pragma: no cover - platform callback
        length = user32.GetWindowTextLengthW(hwnd)
        if length == 0:
            return True
        buffer = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buffer, length + 1)
        # The app sets its title to "InkVault"; the caption suffix Windows adds (" - InkVault") is
        # not part of it, so an exact match is what keeps a stale Explorer window out.
        if buffer.value == WINDOW_TITLE and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
            return False
        return True

    user32.EnumWindows(visit, 0)
    if not found:
        return None
    hwnd = found[0]
    rect = wintypes.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    return hwnd, rect


def _capture_bgra(hwnd, rect):
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)
    width = rect.right - rect.left
    height = rect.bottom - rect.top
    if width <= 0 or height <= 0:
        raise SystemExit("the window has no visible area to capture")

    window_dc = user32.GetWindowDC(hwnd)
    memory_dc = gdi32.CreateCompatibleDC(window_dc)
    bitmap = gdi32.CreateCompatibleBitmap(window_dc, width, height)
    previous = gdi32.SelectObject(memory_dc, bitmap)
    try:
        # PW_RENDERFULLCONTENT (2) is what makes a GPU-composited window answer with its content
        # instead of a black rectangle on Windows 10+.
        printed = user32.PrintWindow(hwnd, memory_dc, 2)
        if not printed:
            user32.BitBlt(memory_dc, 0, 0, width, height, window_dc, 0, 0, 0x00CC0020)

        class BITMAPINFOHEADER(ctypes.Structure):
            _fields_ = [
                ("biSize", wintypes.DWORD),
                ("biWidth", wintypes.LONG),
                ("biHeight", wintypes.LONG),
                ("biPlanes", wintypes.WORD),
                ("biBitCount", wintypes.WORD),
                ("biCompression", wintypes.DWORD),
                ("biSizeImage", wintypes.DWORD),
                ("biXPelsPerMeter", wintypes.LONG),
                ("biYPelsPerMeter", wintypes.LONG),
                ("biClrUsed", wintypes.DWORD),
                ("biClrImportant", wintypes.DWORD),
            ]

        header = BITMAPINFOHEADER()
        header.biSize = ctypes.sizeof(BITMAPINFOHEADER)
        header.biWidth = width
        header.biHeight = -height  # top-down: rows come back in screen order
        header.biPlanes = 1
        header.biBitCount = 32
        header.biCompression = 0  # BI_RGB
        stride = width * 4
        buffer = ctypes.create_string_buffer(stride * height)
        copied = gdi32.GetDIBits(
            memory_dc, bitmap, 0, height, buffer, ctypes.byref(header), 0
        )
        if not copied:
            raise SystemExit("GDI refused to read the captured bitmap")
        return width, height, buffer.raw
    finally:
        gdi32.SelectObject(memory_dc, previous)
        gdi32.DeleteObject(bitmap)
        gdi32.DeleteDC(memory_dc)
        user32.ReleaseDC(hwnd, window_dc)


def _png(width: int, height: int, bgra: bytes) -> bytes:
    """Encode BGRA rows as a PNG. Writing the chunk stream here avoids an image dependency in a
    tool that is otherwise pure stdlib."""

    def chunk(kind: bytes, payload: bytes) -> bytes:
        return (
            struct.pack(">I", len(payload))
            + kind
            + payload
            + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
        )

    raw = bytearray()
    for row in range(height):
        raw.append(0)  # filter: none
        start = row * width * 4
        line = bgra[start : start + width * 4]
        # BGRA -> RGBA, and force opaque alpha: PrintWindow leaves the alpha byte at zero, which
        # would make a correct picture look fully transparent in every viewer.
        for index in range(0, len(line), 4):
            b, g, r = line[index], line[index + 1], line[index + 2]
            raw += bytes((r, g, b, 255))
    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 6))
        + chunk(b"IEND", b"")
    )


def click(x: float, y: float) -> dict:
    """Click at a client position, through the OS rather than the bridge.

    GPUI 0.3.9 answers `Window::dispatch_event` with a private type, so a synthetic mouse event
    cannot be built outside the dependency. Sending the real thing is also the stronger test: it
    goes through the same hit testing, the same focus rules and the same window activation that a
    reader's click does.
    """
    if sys.platform != "win32":
        raise SystemExit("click is implemented for Windows here; use the host's own automation tool")
    import ctypes
    from ctypes import wintypes

    target = _windows_window()
    if target is None:
        raise SystemExit(f"no visible '{WINDOW_TITLE}' window on this desktop")
    hwnd, _rect = target
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    # `PostMessage` rather than `SetForegroundWindow` + `mouse_event`: a foreground change is
    # refused for a background process (Windows' focus-stealing rules), and the cursor would then
    # click whatever window really is in front. A posted `WM_LBUTTONDOWN`/`WM_LBUTTONUP` pair is
    # delivered to this window's own message loop, which is where GPUI's hit testing lives.
    try:
        scale = user32.GetDpiForWindow(hwnd) / 96.0
    except AttributeError:  # older Windows: the app is unscaled here anyway
        scale = 1.0
    # Coordinates are **physical client pixels**, which is what a screenshot is: a point read off a
    # `shot` can be passed to `click` unchanged. The logical position the app lays out in is the
    # same point divided by the DPI scale, and it is reported so a state readout can be compared
    # with it.
    client_x = int(round(x))
    client_y = int(round(y))
    lparam = (client_y << 16) | (client_x & 0xFFFF)
    # GPUI resolves a click against the hovered element, which is set by a mouse-move; without one
    # the press has no hitbox to land on. Focus is sent the same way for the same reason.
    user32.PostMessageW(hwnd, 0x0200, 0, lparam)  # WM_MOUSEMOVE
    user32.PostMessageW(hwnd, 0x0007, 0, 0)  # WM_SETFOCUS
    user32.PostMessageW(hwnd, 0x0201, 1, lparam)  # WM_LBUTTONDOWN, MK_LBUTTON
    user32.PostMessageW(hwnd, 0x0202, 0, lparam)  # WM_LBUTTONUP
    return {
        "clicked": [x, y],
        "client_physical": [client_x, client_y],
        "logical": [x / scale, y / scale],
        "scale": scale,
    }


def screenshot(path: str) -> dict:
    if sys.platform != "win32":
        raise SystemExit(
            "screenshot capture is implemented for Windows here; on macOS capture the window with "
            "`screencapture -l <windowid> -o` and on Linux with the compositor's own tool"
        )
    target = _windows_window()
    if target is None:
        raise SystemExit(f"no visible '{WINDOW_TITLE}' window on this desktop")
    hwnd, rect = target
    width, height, pixels = _capture_bgra(hwnd, rect)
    with open(path, "wb") as handle:
        handle.write(_png(width, height, pixels))
    return {"path": path, "width": width, "height": height}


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
            elif kind == "resize":
                width, height = value.split()
                print(command(bridge, {"cmd": "resize", "width": float(width), "height": float(height)}))
            elif kind == "click":
                x, y = value.split()
                print(json.dumps(click(float(x), float(y))))
            elif kind == "wait":
                time.sleep(float(value) / 1000.0)
            elif kind == "state":
                print(json.dumps(command(bridge, {"cmd": "state"})["state"], ensure_ascii=False, indent=2))
            elif kind == "shot":
                print(json.dumps(screenshot(value)))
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
    resize_parser = sub.add_parser("resize")
    resize_parser.add_argument("width", type=float)
    resize_parser.add_argument("height", type=float)
    click_parser = sub.add_parser("click")
    click_parser.add_argument("x", type=float)
    click_parser.add_argument("y", type=float)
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
        elif args.action == "resize":
            print(command(bridge, {"cmd": "resize", "width": args.width, "height": args.height}))
        elif args.action == "click":
            print(json.dumps(click(args.x, args.y)))
        elif args.action == "shot":
            print(json.dumps(screenshot(args.path)))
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
