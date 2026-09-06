# InkVault Iteration 20 Report

**Status: PARTIAL**

Iteration 20 implements the requested warning/UI fixes and the first native InkVault color-theme subsystem. The implementation is source-audited and the packaged tree is structurally verified, but the sandbox does not provide the repository's Rust 1.98.0 toolchain (`cargo`, `rustc`, `rustfmt`, `clippy-driver`, `just`). Native compile/test/clippy execution therefore remains **not-run** here rather than being represented as passed.

A target-host follow-up compile exposed one warning and three GPUI type errors in the new theme-token integration. This report and artifact now include the narrow compile fix; post-fix native compilation still cannot be executed inside this sandbox.

## What was done

### Native compile follow-up

- Removed the unused `DEFAULT_LIGHT_THEME` re-export from `theme::mod`; the constant remains owned and used internally by `theme::model` / `ThemeRegistry`, so no runtime behavior changes.
- Fixed the three editor-caret `canvas` paint paths that passed the semantic `ThemeColorToken` directly to `gpui::fill`. GPUI 0.2.2 requires `fill(..., impl Into<Background>)`; the token intentionally implements conversions used by normal styled elements, but not `Background`. The caret paths now resolve `TEXT.rgba()` at paint time, preserving live theme switching while using GPUI's supported `Rgba -> Background` conversion.
- Searched all `fill(...)` sites in `crates/app/src/ui/window.rs`; these are the only three direct theme-token uses of that API.

### Small fixes requested before themes

- Removed the stale lowercase `point` import from `crates/app/src/ui/window.rs`; uppercase `Point` remains where actually used.
- Reworked the Git-history popup anchor to derive from the **visible editor origin + shared editor-toolbar geometry**. In editor focus/fullscreen mode the hidden rail/sidebar width no longer contaminates the popup X coordinate, so the popup remains under the Git-history control after that control moves left.

### Native color themes, Zed-like in architecture

Implemented the focused architecture from `inkvault-color-themes-supplement-v1.md` without adding a CSS/browser runtime or a second UI framework:

- App-owned `theme` module inside `crates/app`.
- Versioned Theme Family JSON parsed with the repository's existing `serde` / `serde_json` workspace dependencies.
- Persistent DTOs are separate from render/runtime GPUI colors.
- Typed resolved `ThemeColors`, `ResolvedTheme`, `ThemeRegistry`, and GPUI `GlobalTheme`.
- Appearance mode and theme identity are separate through `ThemeSelection { mode, light, dark }`.
- Legacy string theme settings migrate forward.
- Custom variants are partial refinements over the built-in light/dark base.
- Bad JSON, unsupported schema versions, bad colors, duplicate names, or bad individual local files produce diagnostics while the application keeps an immutable built-in fallback.
- Native theme colors accept only `#RRGGBB` / `#RRGGBBAA`; arbitrary CSS expressions are not evaluated.
- Unknown supported-v1 color/syntax keys are diagnosed and ignored where forward-compatible behavior is safe.
- Basic accessibility contrast diagnostics are emitted for important foreground/background pairs.

### Built-in and portable themes

Added two bundled Theme Family JSON assets containing four variants:

- **InkVault Classic Dark** — portable JSON form of the pre-theme InkVault dark palette and also the emergency dark fallback.
- **InkVault Light** — built-in light fallback.
- **Aurora Night**.
- **Aurora Day**.

The previous dark visual palette remains available even if no local theme loads successfully.

### Selection, live preview, install, reload

Appearance Settings now provide:

- `System`, `Light`, and `Dark` appearance mode.
- Separate selected light and dark theme identities.
- List of all built-in and valid local themes, split by appearance.
- Palette swatches and active/selected state.
- Immediate in-memory preview while choosing a mode/theme.
- **Apply** commits settings; **Cancel** restores the theme that was active before preview.
- Closing the Settings window also rolls back an uncommitted preview.
- **Install JSON…** validates a selected file first and copies it to the InkVault application config `themes/` directory.
- Existing destination names receive a deterministic numeric suffix rather than being overwritten.
- **Reload themes** explicitly reparses the local theme directory without adding another watcher lifecycle.
- **Reset defaults** previews the built-in default light/dark pair.
- System appearance changes switch between the configured light and dark theme when mode is `system`.

Theme files remain application appearance data outside the vault and outside `.obsidian`.

### Semantic rendering integration

The visible first-party surfaces used by this iteration now consume semantic theme roles rather than the previous fixed compile-time palette, including:

- root/surface/sidebar/rail/tab-bar/editor backgrounds;
- active/inactive tabs, hover/selected/border/scrollbar roles;
- normal/chrome/muted text and icon tints;
- accent/link/warning/error roles;
- Markdown heading/strong/emphasis/link/code/blockquote colors;
- lightweight fenced-code comment/keyword/string/number colors;
- editor code-block, search-match and Markdown-highlight backgrounds;
- minimap base/code colors.

Minimap texture signatures now include only a theme generation value in addition to their existing content/geometry inputs. A color change therefore refreshes color-baked minimap pixels without invalidating document source, Markdown projection, editor identity, vault state, or search/index state.

## Changed / new files

| Path | What and why |
|---|---|
| `crates/core/src/session.rs` | Adds `ThemeModePreference` and `ThemeSelection`, defaults, normalization, legacy setting migration, and serialization tests. |
| `crates/app/Cargo.toml` | Uses existing workspace `serde` and `serde_json`; no new third-party version or runtime. |
| `crates/app/assets/themes/inkvault-classic.json` | Portable built-in Classic Dark + Light Theme Family. |
| `crates/app/assets/themes/inkvault-aurora.json` | Additional Aurora Night + Day Theme Family. |
| `crates/app/src/theme/mod.rs` | `GlobalTheme`, semantic tokens, active theme/generation, preview/commit/cancel/system-appearance behavior; follow-up removes the unused `DEFAULT_LIGHT_THEME` public re-export. |
| `crates/app/src/theme/model.rs` | Persistent theme DTOs, resolved colors, partial refinements, syntax-token mapping, contrast diagnostics. |
| `crates/app/src/theme/color.rs` | Strict native hex-color parser and tests. |
| `crates/app/src/theme/registry.rs` | Built-in/user registry, deterministic duplicate policy, selection resolution and safe fallback. |
| `crates/app/src/theme/loader.rs` | Built-in/local loading, validation, diagnostics, size cap, install and reload behavior. |
| `crates/app/src/assets.rs` | Registers bundled theme JSON assets. |
| `crates/app/src/bootstrap.rs` | Initializes global theme state, passes windows for appearance observers, rolls back Settings preview on close. |
| `crates/app/src/main.rs` | Registers the app-owned theme module. |
| `crates/app/src/platform/paths.rs` | Adds JSON theme file-picker options. |
| `crates/app/src/ui/shell.rs` | Replaces the former fixed UI palette with semantic theme-token handles. |
| `crates/app/src/ui/icons.rs` | Lets icon rendering consume semantic tint values. |
| `crates/app/src/ui/editor_block.rs` | Maps Markdown presentation styles to theme syntax/semantic roles. |
| `crates/app/src/ui/syntax.rs` | Maps lightweight code syntax categories to theme roles. |
| `crates/app/src/ui/minimap.rs` | Theme-aware minimap palette and theme-generation texture invalidation. |
| `crates/app/src/ui/window.rs` | Removes warning, installs appearance observers, theme Settings UI/workflow, semantic surface usage, focus-aware Git popup anchoring; follow-up resolves semantic caret color to `Rgba` for GPUI `fill`. |
| `docs/adr/0009-native-json-color-theme-registry.md` | Accepts app-owned JSON ThemeRegistry/GlobalTheme architecture and rejects CSS/runtime/framework alternatives. |
| `docs/architecture/inkvault-color-themes-supplement-v1.md` | Bundles the governing focused theme research supplied for this iteration. |
| `docs/architecture/inkvault-iteration-20-theme-implementation-note.md` | Records implementation scope, semantic coverage, runtime behavior and deliberate deferrals. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Applies the narrow theme/settings/persistence/invalidation delta from the supplement. |
| `scripts/source-audit.sh` | Adds Iteration 20 structural regression checks and updates the old minimap palette expectation. |
| `CHANGELOG.md` | Records Iteration 20 and the native compile follow-up. |
| `docs/iteration_reports/inkvault-iteration-20-report.md` | This report, also delivered separately. |

## Important architecture decisions

1. **Own the small theme subsystem in `crates/app`.** No `gpui-component`, `gpui-themes`, CSS engine, DOM compatibility layer, or new async runtime was introduced.
2. **Keep persistence independent of GPUI serialization.** JSON contains stable hex color specs; only resolved app runtime state contains GPUI color values.
3. **Separate appearance mode from theme identity.** `system/light/dark` answers which appearance is active; `light` / `dark` names answer which palette to use for each appearance.
4. **Always retain complete built-in fallbacks.** External theme failure is a recoverable appearance diagnostic, never an app-start/vault-open dependency.
5. **Partial refinements, no user-theme inheritance graph.** Missing values inherit from the matching built-in base, avoiding dependency cycles and making future semantic-token additions safe for older user themes.
6. **Live preview is transient.** Preview changes global paint state only; persistence happens on Apply, and Cancel/window close restores the pre-preview selection.
7. **Color-only changes do not invalidate document semantics.** Source/projection/search/index state stays intact; only color-baked render caches, currently the minimap texture, key on `ThemeGeneration`.
8. **Local themes are app configuration, not vault data.** The loader uses the application config directory `themes/` location.
9. **Icon glyph replacement remains separate.** This iteration themes icon tint semantically; a future IconTheme registry can replace SVG glyphs without coupling that asset contract to color themes.
10. **Git-history overlay anchoring uses the same toolbar geometry as its trigger.** The focus/fullscreen shell is treated as a different editor origin instead of compensating with a hard-coded screen-center offset.

## Checks

| Command / check | Status | Reason/result |
|---|---|---|
| `bash scripts/source-audit.sh` | **passed** | Final count is recorded after packaging verification below. |
| `python3 -m json.tool crates/app/assets/themes/inkvault-classic.json >/dev/null` | **passed** | Built-in Classic Theme Family is valid JSON. |
| `python3 -m json.tool crates/app/assets/themes/inkvault-aurora.json >/dev/null` | **passed** | Built-in Aurora Theme Family is valid JSON. |
| `diff -u /mnt/data/iter20_baseline/Cargo.lock Cargo.lock` | **passed** | No lockfile/dependency-graph version change. |
| Targeted follow-up source check | **passed** | `theme/mod.rs` no longer re-exports `DEFAULT_LIGHT_THEME`; all three canvas caret `fill` calls resolve `TEXT.rgba()` at paint time. |
| `cmp` against pre-fix Iteration 20 `Cargo.lock` | **passed** | Follow-up changes do not alter dependencies or the lockfile. |
| User target host: `cargo run -p inkvault-app` before this follow-up | **failed (input evidence)** | Reported one unused `DEFAULT_LIGHT_THEME` import and three `E0277` errors where `ThemeColorToken` was passed to `gpui::fill`; both causes are patched in this artifact. |
| Post-fix `cargo run -p inkvault-app --locked --` | **not-run** | Native Rust toolchain is unavailable in the artifact sandbox; must be re-run on the macOS host. |
| `cargo fmt --all -- --check` | **not-run** | `cargo`/`rustfmt` are not installed in the sandbox. |
| `cargo check --workspace --all-targets --locked` | **not-run** | `cargo`/`rustc` are not installed in the sandbox. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/`rustc` are not installed in the sandbox. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`clippy-driver` are not installed in the sandbox. |
| `just check` | **not-run** | `just` and the Rust toolchain are not installed in the sandbox. |
| `unzip -t inkvault-iteration-20-result.zip` | **passed** | Final result archive integrity verified after creation. |
| source audit after extracting the final ZIP | **passed** | Final packaged repository re-audited after extraction; count recorded below. |

**Final source-audit result:** `PASS=379 FAIL=0`  
**Final extracted-ZIP source-audit result:** `PASS=379 FAIL=0`

## Exact build / run / manual verification

On the project macOS host with the pinned Rust 1.98.0 toolchain:

```bash
rustup show active-toolchain
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
just check
cargo run -p inkvault-app --locked --
```

Manual verification:

1. Open **Settings → Appearance** and switch among Classic/Aurora light/dark variants. Selection should preview immediately.
2. Click **Cancel** and verify all open windows restore the theme active before preview; repeat and click **Apply**, relaunch, and verify persistence.
3. In `System` mode, switch macOS appearance Light ↔ Dark and verify the separately configured light/dark theme is selected without reopening the vault.
4. Copy/edit a valid Theme Family JSON and use **Install JSON…**. Verify it appears in the correct Light/Dark list immediately after successful install.
5. Put malformed/unsupported JSON in the local `themes/` directory and click **Reload themes**. Verify diagnostics are shown and valid/built-in themes remain usable.
6. Select a local theme, remove/corrupt its file, reload, and verify the active appearance safely falls back to the corresponding built-in theme.
7. With a long note open, preview themes while watching the editor/minimap: colors should update without changing caret, document scroll anchor, reading/edit projection, or search state.
8. Enter editor focus/fullscreen mode, click the Git-history icon in the editor toolbar, and verify the popup opens under that now-left-aligned icon rather than around the previous center position.
9. Re-run `cargo test -p inkvault-app --locked` specifically after any local edits to theme JSON/model code; parser/registry/session/minimap tests cover the new boundaries.

## Known limitations

- Post-fix native Rust compile/test/Clippy/format verification could not be executed in this sandbox; source-level and archive checks cannot substitute for that runtime/compiler validation. The target-host compile must be repeated on this updated artifact.
- Theme author hot reload is explicit (**Reload themes**) rather than directory-watcher driven, deliberately matching the supplement's small-team v1 scope.
- Color themes can tint current app icons, but arbitrary SVG glyph replacement/IconTheme packages are not part of Iteration 20.
- There is no Obsidian CSS execution or compatibility claim and no Zed/Obsidian importer yet.
- The semantic migration covers the main first-party chrome/editor/minimap/syntax surfaces. Content-derived colors such as Finder-style file labels and neutral modal dimming remain intentional non-theme values; additional stable semantic roles should be added only when their meaning is established.
- The current lightweight code highlighter exposes broad syntax categories (`comment`, `keyword`, `string`, `number`) rather than a Tree-sitter-scale theme vocabulary.

## What matters for the next iteration

1. Re-run `cargo run -p inkvault-app --locked --` and the exact pinned native checks above on macOS first; only expand the theme contract after the updated artifact compiles cleanly.
2. Exercise preview/cancel/system-appearance behavior across multiple open InkVault windows and verify no stale per-window palette state.
3. If theme authoring becomes active, add a compact Theme Showcase/diagnostic surface before expanding the public token vocabulary.
4. Only after color themes stabilize, consider the separately scoped IconTheme registry or a one-shot Zed JSON importer; neither is required by the current foundation.
