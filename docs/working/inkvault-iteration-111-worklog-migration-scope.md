# InkVault — iteration 111 migration scope (GPUI 0.3.9)

This is the working instruction for porting InkVault from `gpui` 0.2.2 to `gpui-pre` 0.3.9.
Every mapping below was checked against the 0.3.9 sources (and, where marked, against the
compiler's own diagnosis), not against memory. Update it when a new break is found; it is the
batch-work checklist for this iteration.

## 1. Versions and dependency recipe

```toml
# workspace
gpui = { package = "gpui-pre", version = "=0.3.9" }
gpui-platform = { package = "gpui-pre-platform", version = "=0.3.9", features = [
    "font-kit", "x11", "wayland",
] }

# crates/app
gpui.workspace = true
gpui-platform.workspace = true
```

- `gpui-pre`'s **library name is `gpui`**, so `use gpui::…` does not change. The package rename is
  what keeps the source readable; there must be exactly one GPUI in `cargo tree`.
- `gpui-pre-platform`'s library name is `gpui_platform`; the dependency key uses an underscore.
- `x11`/`wayland` are Linux backends and are inert on macOS/Windows, but the Linux backend panics
  on the first frame if neither is enabled. `font-kit` is the macOS text system.
- tree-sitter does **not** need to move: 0.3.9 has no tree-sitter dependency. Keep the existing
  pins (`tree-sitter = 0.26.13`, `tree-sitter-md = 0.5.3`) and prove it with `cargo tree -d`.

## 2. Entry point

| 0.2.2 | 0.3.9 | Why |
|---|---|---|
| `gpui::Application::new()` | `gpui_platform::application()` | `Application::new` was removed; the platform crate selects the renderer/windowing/text backend per OS. |
| `use gpui::{App, Application}` | `use gpui::App;` + `gpui_platform::application()` | `Application` is still the type, but no longer constructible directly. |
| `application.run(\|cx: &mut App\| …)` | unchanged | `Application::run` still takes `FnOnce(&mut App)`. |

## 3. Confirmed compile breaks and their replacements

These are the 67 errors from the first `cargo check` after the swap. Each row is a batch.

| # | Symptom | 0.2.2 | 0.3.9 | Rule / caveat |
|---|---|---|---|---|
| A1 | `no Timer in the root` | `gpui::Timer::after(d).await` | `cx.background_executor().timer(d).await` | `Timer` was deleted. `BackgroundExecutor::timer` returns `Task<()>`, which is awaitable. Every call site is inside an async closure, so `cx` is in scope. Remove the `Timer` import. |
| A2 | `no Corner in the root` | `Corner::TopRight` | `Anchor::TopRight` | `Corner` was renamed `Anchor` (geometry.rs). `anchored().anchor(...)` takes `Anchor`. |
| A3 | `cannot find function background_executor` | `gpui::background_executor()` | `cx.background_executor()` | The free function was removed; the executor is owned by `App`/`AsyncApp`. All call sites are inside a closure that has `cx`. |
| A4 | `missing field disabled` | `Menu { name, items }` | `Menu { name, items, disabled: false }` | The new menu model carries a disabled flag. Three initializers in `platform/app_menu.rs`. |
| A5 | `flex_grow takes 1 argument` | `.flex_grow()` | `.flex_grow_1()` | The method now takes an `f32`; the old one-argument-less form is `flex_grow_1`. Use `flex_grow(0.0)` only where a value other than 1 is meant. |
| A6 | `max_offset_for_scrollbar().height` | returned `Size<Pixels>` | returns `Point<Pixels>` | Use `.y`. This is a deliberate API correction, not a wrapper. |
| A7 | `window.focus takes 2 arguments` | `window.focus(&handle)` | `window.focus(&handle, cx)` | Focus is now an app operation. In element callbacks the second parameter is named `app`; in `Context` methods it is `cx`. In `window.update(cx, \|_, window, _\| …)` name the third parameter and pass it. |
| A8 | `paint_image takes 6 arguments` | `paint_image(bounds, corner_radii, data, frame, grayscale)` | `paint_image(bounds, image_bounds, corner_radii, data, frame, grayscale)` | The old `bounds` was the image rectangle. Pass the *clip* bounds first and the drawn rectangle second. Where the two were the same, pass the same value twice; where the code already computed `fitted`, pass `bounds, fitted`. |
| A9 | `ShapedLine::paint/paint_background takes 6 arguments` | `(origin, line_height, window, cx)` | `(origin, line_height, align, align_width, window, cx)` | Text alignment is explicit now. The editor paints left-aligned: `TextAlign::default(), None`. |
| A10 | `ClipboardEntry::ExternalPaths` not covered | `match entry { String, Image }` | add `ExternalPaths(_) => …` | The clipboard can now carry files. The image-paste path ignores them (the file-drop path already handles paths). |
| A11 | `cx.update(...).is_err()` | `AsyncApp::update -> Result<R>` | `AsyncApp::update -> R` | The async context now panics if the app is gone; spawned tasks are cancelled with the app. Drop the `Result` handling in `activation.rs` and update the comment. |

## 4. API facts checked while porting (no change needed, but verified)

| API | Status in 0.3.9 |
|---|---|
| `Render::render(&mut self, &mut Window, &mut Context<Self>)` | unchanged |
| `Context::spawn(async move \|this, cx\| …)` | still `AsyncFnOnce(WeakEntity<T>, &mut AsyncApp)`; existing closures fit |
| `App::open_window(options, \|window, cx\| -> Entity<V>)` | unchanged signature; the closure already returns an `Entity` |
| `WindowOptions` / `TitlebarOptions` | new fields exist; both call sites already use `..Default::default()` |
| `ClipboardItem::new_string`, `item.text()` | unchanged; `entries` is now public but no call site needs it |
| `ImageFormat` | unchanged variants used here (Png/Jpeg/Webp/Gif) |
| `Menu`, `MenuItem`, `SystemMenuType` | same constructors, `Menu` gained `disabled` |
| `PathPromptOptions` | same four fields |
| `PlatformDisplay::{id,bounds}` | unchanged |
| `ElementInputHandler::new`, `EntityInputHandler` | unchanged |
| `WindowControlArea` | unchanged |
| `TextRun`, `HighlightStyle`, `UnderlineStyle`, `FontWeight` | same fields/variants used here |

## 5. Batch procedure

1. Apply one row of §3 across the workspace with a **literal** replacement, and only where the
   replacement is context-free. `A1`, `A2`, `A3`, `A5`, `A6`, `A9` are context-free.
2. `A7` and `A8` are context-sensitive: use the compiler's `-->` locations and check the enclosing
   closure's second/third parameter name before editing.
3. After each batch, run `cargo check -p inkvault-app --all-targets` and keep only the errors that
   remain. Do not "fix" a new error by adding `#[allow]`.
4. When the app compiles, run `cargo check --workspace --all-targets --all-features`; other crates
   may use GPUI only through the app, but tests/examples count.
5. Then `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --all-features
   --locked -- -D warnings`, `cargo fmt --all --check`, `bash scripts/source-audit.sh`.

## 6. Behavioural traps to watch (the compiler cannot catch these)

| Trap | Why it matters | What to check |
|---|---|---|
| `paint_image` argument order | A wrong `image_bounds` silently clips or stretches every picture, formula and minimap. | Open a note with an inline image, a `data:` image, a block formula and the minimap; compare against iteration 110 screenshots/behaviour. |
| `paint` alignment arguments | Passing a non-default `TextAlign` would move every line; passing `None` keeps the editor's own x positioning. | Caret must sit exactly after the last glyph; selection quads must align with glyphs. |
| `.flex_grow_1()` vs `.flex_grow(2.0)` | The reader's layout depends on the timeline strip's fixed basis and the editor's flexible middle. | Read Aloud strip, editor, sidebar, status bar proportions. |
| `window.focus(&h, cx)` in element callbacks | Passing the wrong context would focus in the wrong app state or fail to focus at all. | Click into the editor, rename lane, find field, settings filter; typing must go to the clicked surface. |
| `Timer` via `background_executor().timer` | The caret blink, event pump, autosave and scroll tweens all use it. | Caret blinks; drag a selection near the edge (autoscroll); copy-indicator disappears after its TTL. |
| Clipboard `ExternalPaths` | Pasting a file from Finder must still go through the file path, not be mistaken for text. | Copy a file in Finder and paste into the editor; copy an image and paste; copy text and paste. |
| Menu `disabled: false` | The native menu bar is built once; a wrong default would grey everything. | Open the app menu on macOS; About/Settings/Edit/View items are enabled. |
| `Application` construction | If the platform is built twice or headless, no window appears. | `just dev` opens the landing window; opening a vault opens the workspace. |

## 7. Manual checklist (macOS host)

1. `just dev` → landing window appears, traffic lights in the custom titlebar.
2. Open a plain vault → tree, editor, status bar; type, select, copy/paste text.
3. Open a note with a collapsed image; `Backspace` after it removes the whole construct (iteration
   110 behaviour must survive).
4. Paste an image from the clipboard → preview row appears; paste a file from Finder → file path is
   inserted, not a broken image.
5. Open the minimap and a block formula; both paint at the right size and place.
6. Caret blinks; drag a selection to the window edge and the editor autoscrolls.
7. Open Settings and the theme/font pickers; type in the font filter; clicking focuses it.
8. Open Read Aloud; the strip's layout and timeline proportions are unchanged.
9. macOS menu bar: InkVault/Edit/View items enabled and routed.
10. Close the last window and click the Dock icon → the landing window reopens.

## 8. Verification log

| Command | Result | Note |
|---|---|---|
| `cargo check -p inkvault-app --all-targets` (after dependency swap) | 67 errors | all classified in §3 |
| `cargo check --workspace --all-targets --all-features` | **clean** | one batch fixed every error; no suppressions |
| `cargo fmt --all --check` | **clean** | after `cargo fmt --all` |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **clean** | first run found 11 `let_unit_value` bindings: `let _ = cx.update(…)` is now a unit value because `AsyncApp::update` is infallible |
| `cargo test --workspace --locked` | **1,385 passed, 2 ignored, 0 failed** | 30 suites |
| `bash scripts/source-audit.sh` | **PASS=1025 FAIL=0** | six guards updated: `Timer::after` → `background_executor().timer`, `Corner` → `Anchor`, and the new `ShapedLine::paint` call shape |
| `i18n_catalog.py --check` / `--coverage` | **805 ids, fully covered** | no interface text changed |
| `cargo tree -d --locked` | one `gpui-pre 0.3.9`, no old `gpui` | tree-sitter unchanged and unique |
| Windows cross-check | **blocked** | `openssl-sys` needs a Windows Perl/MSVC toolchain; failure is before app code |

### Manual checklist

§7 was **not run**: this host has no interactive session for the GUI. It remains the acceptance list for
the first native run. The tests above cover the pure logic, and no changed API is platform-gated, but a
launch, image paint, focus and menu check still has to be done by hand.

## 9. What to change if 0.4.x arrives

The same batch order applies. Check `Cargo.toml` first (the package rename and the platform crate), then
`main.rs` (`gpui_platform::application`), then the eleven rows in §3. A new minor version may rename
more types; treat this table as the record of the 0.2.2 → 0.3.9 delta, not as a compatibility layer.
