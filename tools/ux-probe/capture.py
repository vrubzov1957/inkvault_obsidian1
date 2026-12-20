#!/usr/bin/env python3
"""One screenshot abstraction for the UX probe, with a platform backend behind it.

The debug bridge (`crates/app/src/debug_bridge.rs`) reports *which* window the app is in
`state.window` — pid, title, painted bounds and scale — and never owns pixels: this workspace
keeps `unsafe_code` to two audited macOS modules, so the picture is taken from outside the
process. That leaves "how does this host turn a window into a PNG", and the answer is one
interface with one implementation per platform:

    Windows  Win32 GDI: PrintWindow(PW_RENDERFULLCONTENT), BitBlt fallback, PNG encoded here
    macOS    CoreGraphics window list filtered by owner pid, then /usr/sbin/screencapture -l
    other    refused with a message naming the host

`capture_window(state, path)` is the single entry point every caller uses — the `shot`
command, a `script` step, or a test. Each backend implements `CaptureBackend.capture(target,
path)` and its only contract is: write a PNG at `path` or raise `CaptureError` carrying the
reason the host gave. The shared layer validates the file that landed (PNG signature and
IHDR) and returns the uniform answer `{path, width, height, backend, window}`.

Only the Python standard library is used.
"""

from __future__ import annotations

import os
import struct
import subprocess
import sys
import zlib
from dataclasses import dataclass


class CaptureError(RuntimeError):
    """A screenshot that could not be taken, with the reason the host gave."""


@dataclass(frozen=True)
class WindowTarget:
    """The window to capture, as the bridge's `state.window` names it."""

    pid: int
    title: str
    bounds: dict | None
    scale: float

    @classmethod
    def from_state(cls, state: dict) -> "WindowTarget":
        window = state.get("window") or {}
        pid = window.get("pid")
        if not isinstance(pid, int):
            raise CaptureError(
                "the state snapshot has no window.pid; rebuild the app with the current debug bridge"
            )
        return cls(
            pid=pid,
            title=str(window.get("title") or "InkVault"),
            bounds=window.get("bounds"),
            scale=float(window.get("scale") or 1.0),
        )


class CaptureBackend:
    """The platform-specific half: write a PNG of `target`'s window at `path`."""

    name = "abstract"

    def capture(self, target: WindowTarget, path: str) -> None:
        raise NotImplementedError


# --------------------------------------------------------------------------------------
# Windows: Win32 GDI
# --------------------------------------------------------------------------------------


def _windows_window(target: WindowTarget):
    """(hwnd, rect) of the visible top-level window owned by `target.pid` with `target.title`."""
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    found: list = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _param):  # pragma: no cover - platform callback
        length = user32.GetWindowTextLengthW(hwnd)
        if length == 0:
            return True
        buffer = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buffer, length + 1)
        # The app sets its title to "InkVault"; the caption suffix Windows adds (" - InkVault") is
        # not part of it, so an exact match is what keeps a stale Explorer window out. The pid
        # check keeps another running instance out.
        if buffer.value != target.title or not user32.IsWindowVisible(hwnd):
            return True
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == target.pid:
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
        raise CaptureError("the window has no visible area to capture")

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
            raise CaptureError("GDI refused to read the captured bitmap")
        return width, height, buffer.raw
    finally:
        gdi32.SelectObject(memory_dc, previous)
        gdi32.DeleteObject(bitmap)
        gdi32.DeleteDC(memory_dc)
        user32.ReleaseDC(hwnd, window_dc)


def _encode_png(width: int, height: int, bgra: bytes) -> bytes:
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


class WindowsGdiBackend(CaptureBackend):
    name = "windows-gdi"

    def capture(self, target: WindowTarget, path: str) -> None:
        found = _windows_window(target)
        if found is None:
            raise CaptureError(
                f"no visible '{target.title}' window owned by pid {target.pid} on this desktop"
            )
        hwnd, rect = found
        width, height, pixels = _capture_bgra(hwnd, rect)
        with open(path, "wb") as handle:
            handle.write(_encode_png(width, height, pixels))


# --------------------------------------------------------------------------------------
# macOS: CoreGraphics window list + screencapture
# --------------------------------------------------------------------------------------


def _macos_frameworks():
    """CoreGraphics and CoreFoundation through ctypes — no pyobjc dependency."""
    import ctypes

    cg = ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    cf = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
    cg.CGWindowListCopyWindowInfo.argtypes = [ctypes.c_uint32, ctypes.c_uint32]
    cg.CGWindowListCopyWindowInfo.restype = ctypes.c_void_p
    cf.CFArrayGetCount.argtypes = [ctypes.c_void_p]
    cf.CFArrayGetCount.restype = ctypes.c_long
    cf.CFArrayGetValueAtIndex.argtypes = [ctypes.c_void_p, ctypes.c_long]
    cf.CFArrayGetValueAtIndex.restype = ctypes.c_void_p
    cf.CFDictionaryGetValue.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    cf.CFDictionaryGetValue.restype = ctypes.c_void_p
    cf.CFNumberGetValue.argtypes = [ctypes.c_void_p, ctypes.c_int32, ctypes.c_void_p]
    cf.CFNumberGetValue.restype = ctypes.c_ubyte
    cf.CFStringGetCString.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_long, ctypes.c_uint32]
    cf.CFStringGetCString.restype = ctypes.c_ubyte
    cf.CFRelease.argtypes = [ctypes.c_void_p]
    cf.CFRelease.restype = None
    return ctypes, cg, cf


class _MacWindow:
    """One entry of `CGWindowListCopyWindowInfo`."""

    def __init__(self, number: int, pid: int, layer: int, bounds: dict, title: str) -> None:
        self.number = number
        self.pid = pid
        self.layer = layer
        self.bounds = bounds
        self.title = title

    @property
    def area(self) -> float:
        return float(self.bounds["width"]) * float(self.bounds["height"])


def _macos_window_list() -> list[_MacWindow]:
    """On-screen windows as CoreGraphics reports them, or [] if the host refuses the query."""
    ctypes, cg, cf = _macos_frameworks()

    class CGPoint(ctypes.Structure):
        _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]

    class CGSize(ctypes.Structure):
        _fields_ = [("width", ctypes.c_double), ("height", ctypes.c_double)]

    class CGRect(ctypes.Structure):
        _fields_ = [("origin", CGPoint), ("size", CGSize)]

    cg.CGRectMakeWithDictionaryRepresentation.argtypes = [ctypes.c_void_p, ctypes.POINTER(CGRect)]
    cg.CGRectMakeWithDictionaryRepresentation.restype = ctypes.c_bool

    def key(name: str) -> int | None:
        try:
            return ctypes.c_void_p.in_dll(cg, name).value
        except ValueError:
            return None

    def number(dictionary, name: str) -> int | None:
        constant = key(name)
        if constant is None:
            return None
        value = ctypes.c_int64()
        if not cf.CFNumberGetValue(
            cf.CFDictionaryGetValue(dictionary, constant), 4, ctypes.byref(value)
        ):
            return None
        return int(value.value)

    def text(dictionary, name: str) -> str:
        constant = key(name)
        if constant is None:
            return ""
        value = cf.CFDictionaryGetValue(dictionary, constant)
        if not value:
            return ""
        buffer = ctypes.create_string_buffer(512)
        if not cf.CFStringGetCString(value, buffer, 512, 0x08000100):
            return ""
        return buffer.value.decode("utf-8", "replace")

    # kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements
    array = cg.CGWindowListCopyWindowInfo(1 | 16, 0)
    if not array:
        return []
    try:
        windows: list[_MacWindow] = []
        for index in range(cf.CFArrayGetCount(array)):
            entry = cf.CFArrayGetValueAtIndex(array, index)
            bounds_constant = key("kCGWindowBounds")
            rect = CGRect()
            if bounds_constant is None or not cg.CGRectMakeWithDictionaryRepresentation(
                cf.CFDictionaryGetValue(entry, bounds_constant), ctypes.byref(rect)
            ):
                continue
            windows.append(
                _MacWindow(
                    number=number(entry, "kCGWindowNumber") or 0,
                    pid=number(entry, "kCGWindowOwnerPID") or 0,
                    layer=number(entry, "kCGWindowLayer") or 0,
                    bounds={
                        "x": rect.origin.x,
                        "y": rect.origin.y,
                        "width": rect.size.width,
                        "height": rect.size.height,
                    },
                    title=text(entry, "kCGWindowName"),
                )
            )
        return windows
    finally:
        cf.CFRelease(array)


def _macos_window(target: WindowTarget) -> _MacWindow | None:
    """The layer-0 window of `target.pid`, largest first — the app's main window."""
    candidates = [
        window
        for window in _macos_window_list()
        if window.pid == target.pid
        and window.layer == 0
        and window.number != 0
        and window.area > 0
    ]
    if not candidates:
        return None
    candidates.sort(key=lambda window: window.area, reverse=True)
    return candidates[0]


class MacScreenCaptureBackend(CaptureBackend):
    name = "macos-screencapture"

    def capture(self, target: WindowTarget, path: str) -> None:
        window = _macos_window(target)
        if window is None:
            raise CaptureError(
                f"no on-screen window owned by pid {target.pid} (is the app running and visible?)"
            )
        tool = "/usr/sbin/screencapture"
        if not os.path.exists(tool):
            raise CaptureError("screencapture was not found at /usr/sbin/screencapture")
        # `-l` captures the window's own pixels with its shadow off (`-o`) and no sound (`-x`).
        # The `-R` rectangle from the CoreGraphics bounds is the fallback for a host that
        # refuses the window-id mode.
        attempts = [
            (
                [tool, "-x", "-o", "-l", str(window.number), "-t", "png", path],
                "window",
            )
        ]
        if window.area > 0:
            region = "{},{},{},{}".format(
                round(window.bounds["x"]),
                round(window.bounds["y"]),
                round(window.bounds["width"]),
                round(window.bounds["height"]),
            )
            attempts.append(([tool, "-x", "-R", region, "-t", "png", path], "rect"))
        errors: list[str] = []
        for command, mode in attempts:
            if os.path.exists(path):
                os.remove(path)
            result = subprocess.run(command, capture_output=True, text=True)
            if result.returncode == 0 and os.path.exists(path) and os.path.getsize(path) > 0:
                return
            message = (result.stderr or result.stdout or "").strip() or f"exit {result.returncode}"
            errors.append(f"{mode}: {message}")
        raise CaptureError(
            "; ".join(errors)
            + ". On macOS the terminal needs Screen Recording permission (System Settings > "
            "Privacy & Security > Screen Recording)"
        )


class UnsupportedBackend(CaptureBackend):
    """No backend for this host: say so instead of pretending a picture exists."""

    def __init__(self, host: str) -> None:
        self.name = f"unsupported:{host}"
        self.host = host

    def capture(self, target: WindowTarget, path: str) -> None:
        raise CaptureError(
            f"no screenshot backend for host {self.host!r}: this abstraction implements Win32 "
            "GDI (win32) and CoreGraphics + screencapture (darwin)"
        )


# --------------------------------------------------------------------------------------
# The shared layer
# --------------------------------------------------------------------------------------


def _png_dimensions(path: str) -> tuple[int, int]:
    """Read (width, height) from a PNG's IHDR, refusing anything that is not a PNG."""
    with open(path, "rb") as handle:
        header = handle.read(24)
    if len(header) < 24 or header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR":
        raise CaptureError(f"{path} is not a PNG the capture backend wrote")
    width, height = struct.unpack(">II", header[16:24])
    if width == 0 or height == 0:
        raise CaptureError(f"{path} has an empty PNG header")
    return width, height


def backend_for_host(platform: str | None = None) -> CaptureBackend:
    """The backend for `platform` (defaults to this host's `sys.platform`)."""
    host = sys.platform if platform is None else platform
    if host == "win32":
        return WindowsGdiBackend()
    if host == "darwin":
        return MacScreenCaptureBackend()
    return UnsupportedBackend(host)


def capture_window(state: dict, path: str) -> dict:
    """Take one screenshot of the window `state` describes, on any host with a backend.

    `state` is the bridge's `state` snapshot; `state.window` names the window (pid, title,
    painted bounds, scale). The result has the same shape on every host:
    `{path, width, height, backend, window: {pid, title}}`.
    """
    target = WindowTarget.from_state(state)
    backend = backend_for_host()
    directory = os.path.dirname(os.path.abspath(path))
    if directory:
        os.makedirs(directory, exist_ok=True)
    try:
        backend.capture(target, path)
    except CaptureError:
        raise
    except OSError as error:
        raise CaptureError(f"{backend.name}: {error}") from error
    width, height = _png_dimensions(path)
    return {
        "path": path,
        "width": width,
        "height": height,
        "backend": backend.name,
        "window": {"pid": target.pid, "title": target.title},
    }
