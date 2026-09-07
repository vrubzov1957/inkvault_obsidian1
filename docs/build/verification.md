# Iteration 25 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs through ADR-0014, and the Iteration 25 research note `docs/architecture/inkvault-iteration-25-state-language-tree-research.md`. Baseline is the saved Iteration 24 current.

Iteration 25 is **PARTIAL** until this exact artifact is compiled and exercised on the macOS GPUI target. The artifact environment is Debian Linux and has no `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or native macOS window runtime.

## Iteration 24 field evidence consumed by this iteration

The supplied macOS test log reports 118/118 application tests passing. Core reported 33/35: both failures compared the same canonical temporary file through the two macOS spellings `/var/folders/...` and `/private/var/folders/...`. Iteration 25 canonicalizes the expected temporary path in those two tests instead of changing production identity semantics. The same log reports one dead-code warning for `WorkspaceBlockFocus::is_active`; Iteration 25 now uses that API in the editor-focus UI path. Cargo also reported future-incompatibility notices for transitive `block 0.1.6` and `proc-macro-error2 2.0.1`; those are verification debt, not silently upgraded in this UI/state iteration.

## Sandbox/source verification

```bash
bash scripts/source-audit.sh
# Iteration 25: PASS=454 FAIL=1
# Iteration 24 exact baseline rerun: PASS=445 FAIL=1
# The one failure in both artifacts is the same inherited Iteration-23 release-workflow assertion
# about explicit macOS packager config/manual cross-platform workflow dispatch.

bash -n scripts/source-audit.sh
python3 -m py_compile scripts/package_portable.py
```

`Cargo.lock` changes only by adding the already-locked workspace `rusqlite 0.40.2` package as a direct dependency of `inkvault-core`; no package version resolution changed. That direct edge is required by the new system-only main-window state database.

## Required first native pass

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0

just check
just build-release
just dev /absolute/path/to/disposable-vault
```

Equivalent native gates are:

```bash
bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
```

After the test run, inspect the transitive warning details without changing dependency pins blindly:

```bash
cargo report future-incompatibilities --id 1
```

## Interactive Iteration 25 smoke on macOS

1. In a normal vault, rename a note from the inline Obsidian-style title to a name longer than 32 characters and repeat with Cyrillic/emoji. Click the beginning/middle/end to place the caret, press Enter or click away, switch to another note and back. The full stem must survive and the renamed note must reopen normally.
2. Open the top-right `…` document menu near the right/top edge and after shrinking the window to its minimum size. The complete popup must remain inside the live viewport.
3. Confirm a fresh vault uses PT Sans for prose/UI/tree and PT Mono for fenced/whole-document code. In Settings → Editor fonts, apply **Default** (PT Sans + PT Mono), then **Code-like** (PT Mono + PT Mono). Body/code must use one nominal editor size/line-height in edit mode rather than a larger monospace scale.
4. Put the real macOS window in native fullscreen, quit normally, and reopen InkVault. The first main window must be created fullscreen immediately. Exit fullscreen, quit, reopen, and confirm it no longer forces fullscreen.
5. Open external `.py`, `.txt`, and unknown/no-extension files. `.py` must use whole-document code font/syntax, `.txt` must remain literal plain text with no Markdown hiding, and unknown/no-extension input defaults to Markdown. Save As to a different extension and verify the stored language follows the new original path.
6. Open a never-before-configured normal vault and the managed Temporary/system vault. The normal vault starts with sidebar visible; Temporary starts hidden. Change theme, fonts/sizes, sidebar visibility and editor-focus mode, close/switch away, then reopen: the destination vault must paint its own stored presentation on the first frame without inheriting/flashing the previous vault. If focused-editor mode was stored, it must restore the recorded file; deleting that file must clear the stale focus restore safely.
7. Drag a file/folder above and below siblings. The first successful sibling drop must switch the tree to **Manual** and survive restart. Create a new note while Manual is active: it should appear immediately below the active sibling in that parent. Rename/move/delete ranked items and verify ordering metadata follows or removes their paths.
8. Re-run the supplied Iteration 24 regression commands and confirm the two macOS canonical-path tests and the `WorkspaceBlockFocus::is_active` warning are gone.

The exact implementation inventory, sandbox checks, limitations and artifact commands are recorded in `docs/iteration_reports/inkvault-iteration-25-report.md`.

---

# Iteration 16 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs through ADR-0006, and `docs/architecture/inkvault-plugins-markdown-cleanup-supplement-v2.md` for the plugin-specific research boundary. Baseline is the saved Iteration 15 current.

Iteration 16 is **PARTIAL** until the exact artifact is compiled and exercised on macOS Apple Silicon. The artifact environment has no `cargo`, `rustc`, `rustfmt`, `rustup` or `just`. The root `Cargo.lock` is still byte-identical to Iteration 15 and is known stale after adding `inkvault-plugin-runtime`, `inkvault-markdown-cleanup`, Wasmtime/WASI and pulldown-cmark. Regenerate/review it before any `--locked` command.

## Required first native pass

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo generate-lockfile
cargo fetch --locked

./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --release --locked

cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml
just --justfile plugins/markdown-cleanup/Justfile setup
just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
```

Then run InkVault against a disposable vault and exercise Settings → Community Plugins through install → disabled state → enable/validation → rail/card run → preview/cancel → preview/apply → one Undo → stale-result rejection → disable/enable → remove. Negative package cases must fail closed. Production activation additionally requires the ADR/supplement signed/notarized/Gatekeeper and Pulley performance/memory/import-graph P0 evidence.

The exact Iteration 16 source checks, manual steps, known limitations and release commands are recorded in `docs/iteration_reports/inkvault-iteration-16-report.md`.

---

# Iteration 14 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus existing minimap/Live Preview decisions. Baseline is the saved current `inkvault-iteration-13-result.zip`; the applied correction is recorded in `docs/architecture/inkvault-iteration-14-minimap-scroll-model.md`. The externally supplied `obs-12.png` is field evidence only and is intentionally not added as a repository acceptance dependency.

Iteration 14 remains **PARTIAL** until this exact artifact is compiled and exercised on macOS. The artifact sandbox has no `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny` and is not a GPUI target GUI runtime.

## Required sandbox/source checks

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh

# Auxiliary lexical/delimiter balance only; not a Rust parser/compiler.
python3 /tmp/rust_delim_scan.py \
  crates/app/src/minimap/mod.rs \
  crates/app/src/minimap/model.rs \
  crates/app/src/minimap/rasterizer.rs \
  crates/app/src/minimap/worker.rs \
  crates/app/src/ui/minimap.rs \
  crates/app/src/ui/window.rs

# Dependency/foundation pins must remain identical to Iteration 13 current.
cmp Cargo.toml <iteration-13>/Cargo.toml
cmp Cargo.lock <iteration-13>/Cargo.lock
cmp rust-toolchain.toml <iteration-13>/rust-toolchain.toml
cmp Justfile <iteration-13>/Justfile
cmp deny.toml <iteration-13>/deny.toml
cmp crates/app/Cargo.toml <iteration-13>/crates/app/Cargo.toml
```

The exact final source-audit count and packaging checks are recorded in `docs/iteration_reports/inkvault-iteration-14-report.md`.

## Required native compiler/test run

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

## Interactive Iteration 14 smoke

1. Reopen the note represented by supplied `obs-12.png` (or paste the same text). Compare editor and minimap from top to bottom: blank regions, visible colored spans and line-length texture must correspond to Live Preview. A raw Markdown heading/fence marker that is hidden in the editor must not create a colored minimap row.
2. Use ordinary body text longer than 83 readable columns. One source line must occupy multiple minimap visual rows at the same wrap budget; no minimap row may extend beyond the editor-readable width model.
3. Exercise H1/H2/H3, inline strong/emphasis/strike/link, lists with wrapped continuation, horizontal rules and fenced code. The minimap must use the visible projection: hidden fences blank, code body code-colored, list continuation indented, visible inline style colors only where the editor has them.
4. With Minimap Always, scroll a long note using wheel/trackpad. The minimap viewport highlight must move over the overview while the far-right scrollbar remains its own control. Their rendered top/height are allowed to differ; neither should visually merge into the other.
5. Drag only the minimap. It must navigate by minimap projected position and must not acquire scrollbar drag/cursor state. Then drag only the far-right scrollbar; it must navigate the editor independently.
6. Observe the far-right editor scrollbar thumb while scrolling top → middle → bottom without resizing/editing/changing zoom. Thumb height must remain constant. It may change after a real document-length, viewport-height, font-size or UI-zoom change.
7. Repeat the scrollbar test on a note containing very tall wrapped paragraphs/headings/code blocks. GPUI learning/measuring more row bounds must not change thumb height mid-scroll.
8. Profile the same long note with minimap Off and Always. Steady-state scroll must continue reusing one cached `RenderImage`; collect frame-time plus one edit burst to measure the cost of the richer DisplayMap/cell snapshot.
9. Run clippy/build with `-D warnings`. The previously reported unused `MinimapSegmentKind` re-export and `Window` import must be absent.
10. Run `./scripts/source-audit.sh` after deleting/without restoring old Iteration 10 PNGs. The audit must remain green because those intentionally deleted files are no longer requirements.

## Known verification limitations

- The worker now uses the same visible `DisplayMap` and the same 83ch container budget, but it does not shape every off-screen block with GPUI. Proportional glyph advances/kerning can therefore still shift an exact wrap point relative to the native renderer. Full-document synchronous shaping is intentionally not introduced because it would violate the performance/virtualization boundary.
- Tiny character patterns are deterministic two-pixel samples, not a font-derived/downsampled glyph atlas. If native visual acceptance still finds the texture too synthetic after the projection fix, the next measured spike should build a once-per-font/scale atlas rather than returning to per-frame text shaping.
- The stable editor scrollbar deliberately uses logical-list extent rather than GPUI's incrementally learned full pixel extent. It prioritizes non-jumping thumb geometry; a later exact stable pixel-height estimator can replace it if native testing demonstrates a material navigation error.

---

# Iteration 13 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus ADR-0004 for Spotlight. Baseline is user-supplied `osb_v12.zip`. Supplied `spotlight-opt(1).md` and `minimap-opt(1).md` remain byte-identical to the in-repo research copies and are supporting references, not alternate baselines. Applied Iteration 13 decisions are recorded in `docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md`.

Iteration 13 remains **PARTIAL** until this artifact is built and exercised on macOS. This sandbox is Linux and has no `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`.

## Baseline verification debt

Before Iteration 13 edits, `osb_v12` source audit returned `PASS=298 FAIL=5`: four checks required Iteration 10 PNG evidence that is not present in the baseline archive, and one Git-history list guard used a stale source-window grep. Iteration 13 changes those guards to validate the retained Iteration 10 report references and the actual bounded-list invariant; it does not invent the missing screenshots.

## Required sandbox checks

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh

# Auxiliary lexical/delimiter balance only; this is not a Rust parser/compiler.
python3 /tmp/rust_delim_scan.py \
  crates/app/src/minimap/rasterizer.rs \
  crates/app/src/minimap/worker.rs \
  crates/app/src/models/search_state.rs \
  crates/app/src/rich_clipboard.rs \
  crates/app/src/ui/window.rs

# Foundation/dependency pins must not change in Iteration 13.
cmp Cargo.toml <osb-v12>/Cargo.toml
cmp Cargo.lock <osb-v12>/Cargo.lock
cmp rust-toolchain.toml <osb-v12>/rust-toolchain.toml
cmp Justfile <osb-v12>/Justfile
cmp deny.toml <osb-v12>/deny.toml
cmp crates/app/Cargo.toml <osb-v12>/crates/app/Cargo.toml
```

The final exact source-audit count is recorded in `docs/iteration_reports/inkvault-iteration-13-report.md`.

## Required native compiler/test run

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

## Interactive Iteration 13 smoke

1. Open Git History with at least six commits. Hover/select rows across the popup and click near both horizontal edges: the full row width must own hover/selection/click behavior, while the list remains capped at five visible rows.
2. Open `Cmd+P` with an empty global query. The caret must be at query offset 0 over the start of the placeholder, not after the placeholder. Blink cycles must not move the placeholder. Repeat after `Tab` enters FILE/FOLDER scope and clears the query.
3. In Spotlight type ASCII, Cyrillic and emoji/ZWJ, move/select with Left/Right/Shift+Left/Right/Home/End, and exercise `Cmd+A/C/X/V`. The note behind the modal must remain unchanged.
4. On macOS enable Japanese IME in Spotlight. Compose/convert/cancel/finalize text. Marked text must replace the expected query range and the candidate window must anchor to the visible query caret.
5. Verify `Cmd/Ctrl+1..5`, Up/Down, Enter, Tab, Esc and empty scoped Backspace still preserve Iteration 12 command/path/content/frecency behavior.
6. Enable minimap Always for a four-line, 20-line and moderately short note. Content rows must form a compact top-aligned group with stable line pitch; they must not be distributed across the entire minimap height. Blank source rows must remain visible as blank vertical spacing.
7. Use a long note with obvious alternating blank sections, headings, lists and code blocks. The minimap's vertical regions must correspond to the same source regions; headings/code must not displace the geometrically representative bucket line.
8. Compare scroll frame time on the same long note with minimap Off vs Always and profile an edit burst. Steady-state scrolling must keep using the cached image while the viewport thumb moves separately. Do not add glyph caching or incremental raster diffing without a profile demonstrating the need.
9. Paste rich content copied from Safari/Chrome into a note: H1-H3, bold, italic, strike, paragraphs, explicit line breaks, nested lists, links and a table should arrive as valid Markdown.
10. Repeat rich paste from Pages and Word. Exercise both HTML and RTF/textutil routes where the source exposes them. Plain text must remain usable if no rich flavor can be converted.
11. Paste a plain-text-only clipboard and confirm no markup is invented. Paste malformed/partial HTML and confirm it degrades without crashing or making paste unavailable.
12. Confirm ordinary editor Japanese IME/caret behavior from Gate 1 still works; Spotlight input must reuse the GPUI platform boundary rather than destabilize the editor's existing composition state.

## Known verification limitations

- Spotlight `character_index_for_point` still returns the current query caret rather than precise mouse x-to-character hit testing. Keyboard/platform replacement behavior is in scope now; click/drag positioning is a follow-up hardening item.
- The minimap is still word/run texture, not a precomputed per-glyph bitmap atlas. Geometry/source correspondence is the Iteration 13 acceptance target; character-shape parity must be decided from native visual/profile evidence.
- CSS class-only rich formatting cannot be inferred without resolving stylesheet rules. The converter handles semantic HTML and common inline CSS, with RTF→HTML and plain fallbacks.

---

# Iteration 12 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, with ADR-0004 superseding path-only `Cmd/Ctrl+P` behavior. Iteration baseline is the corrected Iteration 11 result. Supplied research is retained verbatim as `docs/architecture/inkvault-minimap-research-v2.md` and `docs/architecture/inkvault-spotlight-research-v1.md`; applied decisions are summarized in `docs/architecture/inkvault-spotlight-minimap-iteration-12.md`.

Iteration 12 remains **PARTIAL** until the artifact is built and exercised on macOS. This sandbox has no `cargo`, `rustc`, `rustfmt`, `just`, or `cargo-deny`, and is not a GPUI target GUI runtime.

## Required sandbox checks

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh

# Compare foundation pins/lock against Iteration 11 baseline.
cmp Cargo.toml <iteration-11>/Cargo.toml
cmp Cargo.lock <iteration-11>/Cargo.lock
cmp rust-toolchain.toml <iteration-11>/rust-toolchain.toml
cmp Justfile <iteration-11>/Justfile
cmp deny.toml <iteration-11>/deny.toml
```

Current result: source audit `PASS=303 FAIL=0`; all five root foundation files above are byte-identical to Iteration 11. `crates/app/Cargo.toml` intentionally adds `image.workspace = true`; `image` was already a workspace dependency and already present in the committed lockfile graph.

## Required native compiler/test run

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

## Interactive Iteration 12 smoke

1. Open a fenced code block and move focus in/out. The surface/spacing/corners must remain stable and exactly one language/COPY control group must exist, on the opening/header surface.
2. Use a proportional editor font and source lines indented by 4, 8 and 12 literal spaces. Guides must align to 4/8/12 actual space advances, not `ch`/zero-glyph columns; soft-wrapped continuation rows still must not invent guides.
3. Enable the minimap on a long note, then continuously scroll/drag the editor viewport without editing. Base minimap pixels must remain stable while only the viewport thumb moves; use Instruments/Metal capture if available to verify no per-scroll texture rebuild/upload.
4. Edit repeatedly in the long note. The previous minimap remains usable until the coalesced snapshot arrives; accepted revisions update the texture without the old thousands-of-quads frame cost. Resize the window and move between normal/Retina DPI if possible; the texture must refresh to the new device-pixel size.
5. Verify minimap whitespace/word texture resembles the source structure better than the old solid-run approximation. Character-level bitmap fidelity is intentionally not an acceptance criterion yet.
6. Press `Cmd+P` with empty input: recent files should appear immediately; on an upgraded Iteration 11 session, recent files should bootstrap from existing per-file view-state history even before Spotlight frecency has accumulated.
7. Type a query matching commands and paths. Up to five commands appear first, followed by files/folders; indexed content arrives later without resetting an already moved selection.
8. Use `Cmd+1`…`Cmd+5` on displayed top commands and verify the existing native command handler executes. Plain `1`…`5` without the platform modifier must remain query text.
9. Select a Markdown file and press `Tab`: breadcrumb changes to FILE scope and content search is limited to that file. Repeat on a folder: only descendants match. `Esc`, or Backspace with an empty scoped query, returns to global Spotlight.
10. Repeat folder scope with a real folder name containing `_`, `%` or `^`; the SQL scope must treat those path characters literally.
11. Activate a content hit and verify the note opens and the current-source match resolution selects/reveals the match rather than trusting stale indexed byte offsets.
12. Reopen `Cmd+P` after using files/commands/queries and after normal quit/relaunch; verify bounded frecency order persists. Rename a note/folder and verify recent-file history follows the reconciled path.
13. Native limitation check: test non-ASCII/IME input in Spotlight. Any mismatch is an Iteration 13 input-shell issue, not grounds to route edits through a second custom IME path; the planned fix is to reuse the platform `InputHandler` contract.

## Performance evidence to capture

For the minimap, record frame time while scrolling with minimap Off vs Always on the same long note, plus one edit burst. The important distinction is steady-state scroll (same cached `RenderImage`) versus revision refresh. If steady-state still regresses materially, capture a profile before adding the optional character-pattern atlas or incremental raster diffing.

---

# Iteration 11 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
Supporting research: `docs/architecture/inkvault-foundation-research-v2.md`.
Iteration baseline/current for the native-crash hotfix: the previously delivered `inkvault-iteration-11-result.zip`. The original Iteration 11 was itself based on the saved Iteration 10 current.
Visual inputs retained in-repo: `docs/ui/iteration-11-current-workspace.png` (supplied `obs-10-screen.png`) and `docs/ui/iteration-11-block-current.png` (supplied `obs-11-block.png`); both are reference/evidence only, not source baselines.

Iteration 11 is reported as **PARTIAL** until the corrected artifact is rerun natively. The first native run exposed a GPUI 0.2.2 `TextLayout` lifecycle panic caused by reading shaped geometry during virtual-list row construction. The hotfix publishes shaped layouts to the shared cache only from paint, after GPUI measurement/prepaint; adjacent Stage 2 input/IME consumers were re-audited. The design/update is recorded in `docs/architecture/inkvault-input-session-iteration-11.md`.

The artifact sandbox does not provide `cargo`, `rustc`, `rustfmt`, `rustup`, `just` or `cargo-deny`, and it is not a macOS GUI runtime. Therefore native compile, formatting, clippy, Rust tests, dependency audit, GPUI runtime and real IME/candidate-window behavior are not claimed as passed. `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile` and `deny.toml` remain byte-identical to the pre-hotfix Iteration 11 artifact.

## Checks run in this sandbox

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh

# Auxiliary comment/string-aware delimiter scan only; not a Rust parser/compiler substitute.
python3 /tmp/rust_balance_iter11.py \
  crates/app/src/ui/editor_block.rs \
  crates/app/src/ui/window.rs \
  crates/core/src/document/editor_adapter.rs \
  crates/core/src/session.rs \
  crates/core/tests/coordinates.rs \
  crates/core/tests/editor_properties.rs

cmp Cargo.toml <pre-hotfix-iteration-11>/Cargo.toml
cmp Cargo.lock <pre-hotfix-iteration-11>/Cargo.lock
cmp rust-toolchain.toml <pre-hotfix-iteration-11>/rust-toolchain.toml
cmp Justfile <pre-hotfix-iteration-11>/Justfile
cmp deny.toml <pre-hotfix-iteration-11>/deny.toml
```

Expected/current source-level results for this artifact:

- `bash -n scripts/source-audit.sh` — **passed**;
- `./scripts/source-audit.sh` — **passed**; exact final count is recorded in the Iteration 11 report generated with this hotfix;
- auxiliary delimiter/lexical balance scan across all changed Rust files — **passed**;
- workspace manifest/lock/toolchain/Justfile/deny comparison — **passed, byte-identical**;
- changed/new text trailing-whitespace scan — **passed**.

These checks validate structural invariants only. They do **not** establish Rust type correctness, native GPUI rendering, IME behavior, visual smoothness or crash durability under real OS conditions.

## Required native compiler/test rerun

Run from repository root on a machine with the pinned Rust 1.98.0 toolchain and project utilities available:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

If native diagnostics expose a GPUI 0.2.2 incompatibility, keep the exact diagnostics and follow the handbook upstream/ADR process instead of changing the pinned foundation dependency opportunistically.

For this hotfix, make the first run with a backtrace enabled so any remaining lifecycle fault is actionable:

```bash
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

## Interactive Iteration 11 smoke

Use a disposable Git-backed vault with one clean and one modified note, at least one note with commits on one day and another with commits across multiple days, nested source indentation/lists, long soft-wrapped paragraphs, Cyrillic, emoji/ZWJ and Japanese IME availability.

1. Verify toolbar ordering is **Back → Forward → Git history**. In a non-Git vault the Git icon must be absent.
2. Verify Git-history icon state: clean active note → gray; saved active note with Git diff → blue; historical preview → yellow.
3. With a clean note, open history and verify `Commit now` is absent. Modify/save the note, wait for status refresh, and verify `Commit now` appears. During a real commit it may read `Committing…`, then disappears when the file becomes clean.
4. Select a historical snapshot and verify its full row retains the selected background while previewing/loading. Date remains left aligned; `+/-` stats and restore arrow form a right-aligned group.
5. Verify history header uses date-only endpoints. If oldest/newest commits are on the same calendar date, only one date is shown; otherwise a compact date-only range is shown.
6. With more than five commits, verify no more than five rows are visible and trackpad/wheel/Up/Down navigation remains smooth. `Cancel` must appear in read-only preview and restore the writable live state.
7. Create a long paragraph that wraps to at least four visual rows. Place the caret at several x positions and press Up/Down repeatedly: movement must advance exactly one shaped visual row and retain preferred x as closely as glyph boundaries allow. Repeat with Shift+Up/Down and proportional/heading text.
8. Repeat visual Up/Down at the top/bottom edge of the virtual-list viewport and across adjacent logical lines; verify no unexpected multi-row jump when an adjacent layout is not already shaped.
9. Type ASCII, Cyrillic and emoji/ZWJ through normal keyboard input and verify each printable input is inserted exactly once. Test Backspace/Delete/Enter/Tab/arrow commands for no duplicate platform insertion.
10. On macOS, enable Japanese IME. Compose and convert text, move/cancel/finalize the candidate sequence, and verify the candidate window follows the visible caret. One Undo after a finalized composition must return exactly to the pre-composition source/caret state.
11. On indented source lines (4/8/12 spaces and tabs), verify guides correspond to actual leading source indentation. Force those lines to soft-wrap and verify continuation rows do **not** receive a vertical guide merely from presentation/hanging offset. Fenced code must not get generic Markdown indent guides from its code contents.
12. Select text in both forward and reversed directions, scroll the file, wait at least one second, quit normally and reopen. Verify top line, active caret edge and selection anchor/direction are restored.
13. Repeat state restoration after forced termination, but first stop interaction for more than one checkpoint interval. Verify the latest completed checkpoint restores. Then force-quit inside the one-second checkpoint window and confirm the documented bounded loss window rather than assuming zero-loss persistence.
14. Confirm a legacy Iteration 10 session file still opens normally: missing `selection_anchor_offset` must behave as insertion caret only.
15. Capture a fresh macOS screenshot of the toolbar/history popup and one editor screenshot containing both actual indentation and a soft-wrapped continuation row.
16. **Crash regression:** cold-start directly into a note with long wrapped text/list items. The app must not panic in `gpui-0.2.2/src/elements/text.rs`. Before interacting, resize the window enough to rewrap the note, then click/drag the caret and use Up/Down. This exercises list-row construction, prepaint, cache publication and event-time geometry in sequence.
17. During Japanese IME testing, switch notes or otherwise invalidate the old composition range, then continue/cancel the platform composition. A rejected stale range must not destroy redo state or leave a phantom composition transaction.
18. **Caret-follow scrolling:** place the caret near the bottom edge of a long note and hold Down. The editor viewport must advance by the minimum pixel amount needed to keep the shaped caret visible; repeat while moving through multiple soft-wrapped rows of the same logical source line. Hold Up at the top edge and verify symmetric upward scrolling. Also cross logical-line boundaries with Left/Right and confirm the caret never disappears outside the viewport.
19. **Fenced-code focus stability:** use a one-line and a multi-line fenced code block. Move the caret into and out of the block repeatedly. The background must remain one connected rounded surface with the same outer top/bottom spacing in both states; focus may reveal/hide the raw fence markers/info string, but must not create detached blank strips or remove the outer corners.

## Handbook gate snapshot after Iteration 11

- **Gate 0 — PARTIAL / native rerun required.** Dependency/toolchain policy is unchanged and source audit is green; native `fmt/clippy/test/deny/build` remain unavailable here.
- **Gate 1 — PARTIAL, materially advanced.** Rope-metric UTF-8↔UTF-16 mapping, GPUI `EntityInputHandler`, composition grouping, Unicode/Japanese fixtures and candidate-bounds plumbing now exist. Real Japanese IME/candidate placement and native compile/runtime evidence remain mandatory.
- **Gate 2 — PARTIAL.** Existing Live Preview/parser projection remains unchanged; this iteration keeps source offsets authoritative and does not add a parallel editor model.
- **Gate 3 — PARTIAL, materially advanced.** Up/Down now uses exact rendered `TextLayout` geometry for visible soft-wrapped rows and retains preferred x. Off-cache adjacent blocks intentionally fall back to logical movement until shaped; large-note/native smoothness evidence remains open.
- **Gate 4 — PARTIAL.** Existing durable document save/conflict semantics remain intact. Session view state now adds atomic, coalesced caret/selection/viewport checkpoints, but this is UI state rather than document durability.
- **Gate 5 — PARTIAL.** Existing watcher/search/index paths are unchanged; no new large-vault benchmark evidence is produced here.
- **Gate 6 — PARTIAL, advanced.** Requested Git-history alignment/conditional action/selection state and source-only indentation guide behavior are implemented at source level; fresh native visual evidence remains open.
- **Gate 7 — OPEN.** Signed/notarized release artifacts are not produced in this iteration.

---

# Iteration 15 verification — minimap geometry, stable scrollbar, rich paste and embedded images

Baseline: user-supplied `obs_v14(1).zip`. Architecture authority: foundation handbook plus ADR-0005.

The artifact sandbox does not contain Rust/cargo/rustfmt/clippy/just and is not a macOS/GPUI runtime. Source-audit results are useful structural evidence only; they do not replace the commands below.

## Required native commands

Run from repository root on macOS with the pinned Rust 1.98.0 toolchain:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
just check
just package-macos
```

Launch against a disposable vault:

```bash
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
# or the repository-native recipe:
just dev /absolute/path/to/disposable-vault
```

## Manual acceptance

1. Paste the same browser content used for the Iteration 15 `ink.md`/`obs.md` comparison. Inspect saved Markdown: `<mark>` content must become `==...==`; citation brackets must not be escaped merely for being brackets; browser block CSS must not invent semantic bold; ordered-list continuations must use a Markdown hard break and four-space continuation indentation; card-like list descendants must stay under their item.
2. Verify spaces at rich/plain boundaries: `bold + plain`, `italic + plain`, and linked text followed by ordinary text must not concatenate or gain spurious spaces.
3. Put two links on one logical line. Move the caret through plain text on that line: both remain collapsed. Enter the exact source range of the first link: only that link's raw Markdown/target is revealed. Move into the second and verify the first collapses again.
4. Open a note containing `![](data:image/png;base64,...)`. With the caret outside that exact image source, a standalone image row renders the image preview. Click/place the caret on the image source and verify only that image expands to raw Markdown/base64. Move away and verify the preview returns.
5. Repeat the previous step with the supplied small PNG/JPEG examples and one deliberately malformed/oversized data URI. Malformed/unsupported content must fail to a bounded placeholder without a crash, unbounded retry loop, or payload text in logs. An `https://...` image must not trigger network fetch.
6. While a large embedded image is visible, type repeatedly elsewhere in the same note and scroll. Confirm the UI remains responsive and the same unchanged payload is not repeatedly decoded. Capture a profile/log trace if responsiveness regresses before changing architecture.
7. Create a short note whose minimap content is shorter than the panel. Scroll editor content where possible: miniature content remains top-packed and the viewport overlay must not travel into blank panel space as though miniature content filled the whole height.
8. Create a long note with long body lines wrapping near the 83-column readable width. Compare editor viewport and minimap overlay top/middle/bottom: the overlay must cover the corresponding projected visual rows. Drag/click the minimap and verify source navigation stays aligned.
9. On a long note, scroll slowly. The minimap's own window should remain steady while the editor viewport stays within its comfort region, then follow when the viewport approaches the minimap edge. The content texture and overlay are separate; do not require the minimap window to mirror the editor scrollbar one-for-one.
10. Without resizing, editing, zooming or changing font size, scroll top → middle → bottom while watching the far-right scrollbar thumb. Thumb height must remain constant; position should move smoothly, including fractional motion inside a tall top item.
11. Repeat with headings, code blocks and very tall wrapped paragraphs. Record any remaining progress approximation separately from thumb-height oscillation; do not reconnect scrollbar geometry to minimap state.
12. Exercise a note above 4096 projected minimap rows. Navigation/overlay mapping should remain source-correct, but the miniature texture may be globally sampled; verify this limitation is visually acceptable before raising the raster bound.

---

# Iteration 19 follow-up verification — document scrollbar, focus icon, animated top, Reading breaks

Run the normal native command set, then verify these target-host regressions explicitly:

1. On a long variable-height Markdown note, scroll top → middle → bottom and back. The far-right editor scrollbar must track the **whole source document** and must not reach top/bottom while editor content can still move. Minimap follow-window drift must not move or clamp the scrollbar thumb.
2. Repeat with the minimap disabled, `Auto`, and `Always`; editor scrollbar position must be the same for the same editor viewport.
3. Drag the editor thumb over a long mixed-height note. It must navigate proportionally through source-document position without using the minimap or a cold-row pixel maximum.
4. The focus/fullscreen control beside Reading Mode must show only two diagonal arrows (down-left/up-right), have no persistent border/fill, and change only the icon to the accent color when active.
5. Scroll down until the toolbar up-arrow appears and click it. Return-to-top should complete quickly with a short ease-out animation, not a single-frame jump. Repeated clicks must not leave competing animations.
6. Reading Mode: `alpha\nbeta` in one paragraph must render as `alpha beta`; `alpha  \nbeta` and `alpha\\\nbeta` must retain a hard visual line break while hiding the marker. Blank lines, new list items, headings, quotes, rules and fenced code must remain structural boundaries. Toggle Reading Mode at mid-document and verify the viewport stays on the same physical source area.
7. Repeat session save/restart while Reading Mode is active. The restored viewport anchor must resolve through physical source lines, not a Reading-mode visual-block index.

CommonMark reference for line-break acceptance: <https://spec.commonmark.org/0.31.2/#hard-line-breaks> and <https://spec.commonmark.org/0.31.2/#soft-line-breaks>.
