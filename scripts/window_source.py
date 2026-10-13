"""The `ui::window` module as one text, for `scripts/source-audit.sh`.

Iteration 68 split the former `crates/app/src/ui/window.rs` into
`crates/app/src/ui/window/`: `mod.rs` keeps the bulk of the window and ~30 focused
submodules hold the rest. The audit's guards, however, were all written against the
single file: they read its whole text and then locate a function with
`text.index("fn name(")` and slice it out by scanning for the next `fn` marker. Rebuilding
that one text from the module's files keeps every one of those guards working unchanged,
so the split stays what it was -- a relocation -- and the audit does not have to be
rewritten by hand.

Files are concatenated with `mod.rs` first (that is where most of the guards' target
functions still live) and the rest in a stable order. A boundary marker that looks like
both an indented and a top-level `fn` item is inserted between files, so a `body()` helper
that scans for the next `"\n    fn "` or `"\nfn "` stops at the end of the file the
function actually lives in instead of running on into the next one.
"""

from functools import lru_cache
from pathlib import Path

_MODULE_DIR = Path(__file__).resolve().parent.parent / "crates/app/src/ui/window"

# Not valid Rust on purpose: it is never compiled, only scanned for, and it matches every
# "next item" marker the audit's inline helpers use.
_BOUNDARY = (
    "\n    fn __audit_window_file_boundary__() {}\n"
    "fn __audit_window_file_boundary__() {}\n"
)


def files():
    """The module's source files, `mod.rs` first, then the rest by name."""
    paths = sorted(_MODULE_DIR.glob("*.rs"))
    paths.sort(key=lambda path: (path.name != "mod.rs", path.name))
    return paths


@lru_cache(maxsize=1)
def text():
    """The concatenated source of every file in the `ui::window` module."""
    return "".join(
        path.read_text(encoding="utf-8") + _BOUNDARY for path in files()
    )
