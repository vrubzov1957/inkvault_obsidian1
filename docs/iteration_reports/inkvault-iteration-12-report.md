# InkVault — Iteration 12 report

**Status: PARTIAL**  
**Date:** 2026-09-05  
**Baseline:** corrected `inkvault-iteration-11-result.zip` (the current Iteration 11 artifact supplied by the previous iteration)  
**Primary architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, with ADR-0004 narrowly superseding the old path-only `Cmd/Ctrl+P` rule.  
**Iteration research inputs:** user-supplied `minimap-opt.md` and `spotlight-opt.md`, copied byte-for-byte into `docs/architecture/` and used as reference material, not as an alternate source baseline.

`PARTIAL` is deliberate: the source-level implementation for the requested Iteration 12 slice is complete, but this sandbox has no Rust toolchain and is not a macOS/GPUI GUI runtime. Native `fmt/clippy/test/build`, real frame-time minimap profiling, and native Spotlight/IME interaction therefore remain unverified rather than being reported as passed. The proposed LLM agent is also intentionally deferred to the later staged milestone described by the supplied research; no placeholder network/agent code was added.

## What was done

### 1. Field-test fixes

- **Fenced-code header duplication:** language/COPY chrome now has exactly one structural owner: the `OpeningFence` visual row. Code body and closing-fence rows cannot emit a second header. Focus may still reveal/hide literal fence markers/info text, but surface geometry and chrome ownership no longer change.
- **Editor indent-guide x placement:** guide count still comes from real Markdown source indentation, but one indentation level is now `4 ×` the measured advance of the configured editor font's literal space glyph. The editor's 83ch readable-width policy still uses GPUI `ch`; source indentation no longer does. This fixes the proportional-font case where a four-space indent was visually landing near eight spaces.
- Generic editor indent guides remain clipped to the real source row and remain disabled for fenced-code contents, so soft-wrap presentation geometry does not create extra semantic indentation.

### 2. Minimap v2 — cached image instead of thousands of GPUI primitives

The earlier bounded/coalesced minimap model and worker were retained. Only the expensive paint layer was replaced, following the supplied VS Code/GPUI research:

- Added a bounded CPU rasterizer that turns one accepted `MinimapSnapshot` into one fixed BGRA pixel buffer for the current minimap device-pixel size.
- Added a `MinimapTextureCache` keyed by document id, revision, device width/height and source-column setting. A new `RenderImage` is created only when that signature changes.
- Steady-state frames now paint the minimap base with **one `Window::paint_image`** call. The viewport thumb is a separate single `paint_quad`, so ordinary scrolling moves only the thumb and does not rebuild/upload minimap content.
- The old per-row segment cap was removed because semantic runs no longer map to GPUI scene primitives. Whitespace gaps are preserved in the raster, improving structural fidelity without restoring the old N-thousands-draw-call path.
- Replaced texture images are explicitly dropped from the GPUI image cache.
- Character-level precomputed glyph/bitmap patterns are intentionally not added yet: the supplied research recommends profiling the base image-blit architecture first.

### 3. Cmd/Ctrl+P Spotlight — deterministic M0–M3 foundation

The previous path-only Quick Open has been evolved into a sectioned launcher while reusing existing InkVault authorities instead of creating a second search stack:

- **Empty query:** shows recent files and recent indexed queries, ranked by persisted frecency. Old Iteration 11 sessions with no Spotlight history bootstrap file recents from the already-persisted per-file view-state LRU.
- **Typed query:** renders up to five command matches first, then files/folders from the existing Nucleo path matcher, then body-content hits from the existing asynchronous SQLite FTS worker.
- Commands receive a cheap fuzzy lexical score plus a bounded frecency bonus; displayed top commands can be executed with `Cmd/Ctrl+1..5`, while plain digits remain normal query input.
- Added folders to the path matcher so `Tab` can narrow either a selected Markdown file or a selected folder.
- **Tab-to-narrow:** switches to explicit FILE/FOLDER scope with a breadcrumb. File scope uses exact relative-path filtering; folder scope uses an escaped SQL `LIKE` prefix so real `_`, `%` and `^` path characters remain literal.
- Scoped and global Spotlight content results reuse the existing generation-guarded search worker. Slow/late FTS publication updates only the content section and preserves the user's current selection by stable item identity rather than raw index.
- `Esc`, or Backspace on an empty scoped query, leaves the narrowed scope; Enter activates the selected command/path/content hit.
- Content-hit activation reuses the existing current-source match resolution rather than trusting stale indexed byte offsets.
- Added bounded persisted frecency namespaces for files, commands and queries. They ride the existing one-second coalesced/atomic session writer and participate in known-path rename reconciliation.
- The persistent `Cmd/Ctrl+Shift+F` global-search sidebar remains available as the long-lived search surface.

### 4. Architecture/documentation

- Added ADR-0004 for the intentional `Cmd/Ctrl+P` boundary change instead of silently contradicting the handbook.
- Added an Iteration 12 integration note describing code-block ownership, source-space indentation geometry, image-backed minimap caching, Spotlight source/ranking/persistence ownership and explicit deferrals.
- Copied both supplied research documents verbatim into the repository.
- Updated the handbook cross-references, verification checklist, changelog and source audit.

## Changed / new files

| Path | What / why |
|---|---|
| `CHANGELOG.md` | Records Iteration 12 scope, checks and explicit deferrals. |
| `crates/app/Cargo.toml` | Adds direct `image.workspace = true` usage for `RenderImage` frame construction; no dependency version changed and lockfile stays unchanged. |
| `crates/app/src/main.rs` | Registers the new Spotlight module. |
| `crates/app/src/minimap/mod.rs` | Exports the rasterizer layer. |
| `crates/app/src/minimap/rasterizer.rs` | New fixed-buffer BGRA minimap rasterizer plus buffer/whitespace regressions. |
| `crates/app/src/minimap/worker.rs` | Removes per-row paint-segment cap while retaining bounded snapshot production. |
| `crates/app/src/models/search_state.rs` | Adds Spotlight mode, sectioned source state, scope state and stable-selection restoration. |
| `crates/app/src/models/vault_model.rs` | Includes folders, but not images, in the existing Nucleo path matcher. |
| `crates/app/src/spotlight/mod.rs` | New Spotlight module boundary. |
| `crates/app/src/spotlight/commands.rs` | Command catalog, fuzzy ranking and command-frecency bonus. |
| `crates/app/src/spotlight/frecency.rs` | Shared frequency × recency bucket scoring. |
| `crates/app/src/spotlight/model.rs` | Spotlight item/scope/stable-key model. |
| `crates/app/src/ui/editor_block.rs` | Makes guide spacing use one measured source-space cell × four; adds regression. |
| `crates/app/src/ui/minimap.rs` | Replaces per-segment scene painting with cached `RenderImage` + separate thumb overlay. |
| `crates/app/src/ui/quick_open.rs` | Adjusts launcher sizing for the sectioned Spotlight shell. |
| `crates/app/src/ui/window.rs` | Integrates single-owner code-block header, actual space measurement, Spotlight input/routing/sections/frecency/scoping/async FTS, and minimap texture cache. |
| `crates/core/src/quick_open.rs` | Adds `PathItemKind::{Markdown,Folder}`. |
| `crates/core/src/session.rs` | Adds bounded file/command/query frecency state and rename-aware persistence. |
| `crates/search-index/src/model.rs` | Adds optional exact-file/folder `SearchScope` to requests. |
| `crates/search-index/src/lib.rs` | Adds scoped FTS queries and literal escaping for folder-prefix matching. |
| `crates/search-index/src/reader.rs` | Passes request scope through the existing background search worker. |
| `crates/search-index/tests/ranking.rs` | Adds exact-file/folder scope and SQL wildcard-path regressions. |
| `docs/adr/0004-spotlight-unifies-quick-open-sources.md` | Records the path-only Quick Open → multi-source Spotlight decision and boundaries. |
| `docs/adr/README.md` | Adds ADR-0004 to the decision index. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Marks the narrow Cmd/Ctrl+P rule as superseded by ADR-0004; no broad handbook rewrite. |
| `docs/architecture/inkvault-minimap-research-v2.md` | Verbatim copy of supplied `minimap-opt.md`. |
| `docs/architecture/inkvault-spotlight-research-v1.md` | Verbatim copy of supplied `spotlight-opt.md`. |
| `docs/architecture/inkvault-spotlight-minimap-iteration-12.md` | New concise implementation/deferral note for this iteration. |
| `docs/build/verification.md` | Adds Iteration 12 native/manual/performance verification matrix. |
| `scripts/source-audit.sh` | Adds source guards for code-block ownership, real-space indent geometry, image-backed minimap, Spotlight/scoped FTS/frecency/stable selection. |
| `docs/iteration_reports/inkvault-iteration-12-report.md` | This report, included in the deliverable repository. |

## Important architecture decisions

1. **One structural code-block header owner.** Focus state only changes source-marker visibility; it cannot change which row owns language/COPY or block geometry.
2. **Do not use `ch` for Markdown indentation geometry.** `ch` remains appropriate for the deliberate readable-width policy; indent guides use the configured editor font's measured literal-space advance because indentation is defined in source spaces.
3. **Minimap semantic model stays; paint representation changes.** No second editor, no list-wide shaping, no per-frame semantic rebuild. Snapshot → bitmap → cached `RenderImage`; viewport thumb is independent.
4. **No premature incremental minimap diff/character atlas.** First native-profile the one-image architecture. Add per-character pattern fidelity only if measurements justify it.
5. **Spotlight reuses existing authorities.** Nucleo remains path authority; SQLite FTS remains body-search authority; existing command handlers remain action authority. No duplicate search/index/domain mutation layer was introduced.
6. **Late async results are identity-stable.** Content publication preserves selected item by stable key and stale search generations are ignored/cancelled.
7. **Frecency is derived app-support state.** Three bounded namespaces share one scoring model and the existing coalesced atomic session persistence path; no vault Markdown is modified for launcher history.
8. **LLM agent is deferred, not stubbed.** Provider abstraction, cancellation, bounded tool/cost loop, diff-preview writes and memory policy must be implemented as a coherent later milestone. Iteration 12 deliberately stops at the deterministic launcher foundation.
9. **Dedicated Spotlight `InputHandler` remains the next input-shell step.** The current launcher uses existing workspace key routing, so native IME/text-selection parity with the Stage-2 editor input bridge is not yet claimed.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax is valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=303 FAIL=0`. |
| Comment/string-aware delimiter scan over all changed Rust files | **passed** | 20 changed/new `.rs` files: `PASS=20 FAIL=0`; structural aid only, not a Rust parser/compiler. |
| Introduced trailing-whitespace scan over changed source/docs/config | **passed** | No new trailing whitespace introduced; inherited baseline whitespace is left untouched. |
| `cmp` root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml` vs Iteration 11 | **passed** | All five root foundation files are byte-identical. `crates/app/Cargo.toml` intentionally adds only the existing workspace `image` dependency. |
| Verbatim comparison of supplied research vs copies under `docs/architecture/` | **passed** | Both research files are byte-identical to their supplied inputs. |
| Removed-symbol scan for prior `SearchMode::QuickOpen`, old quick-result state, old minimap segment cap and old indent metric name | **passed** | No live source occurrence; the audit script intentionally mentions `MAX_SEGMENTS_PER_ROW` in a negative guard. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in the sandbox. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`rustc` are not installed. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/`rustc` are not installed. |
| `cargo deny check` | **not-run** | `cargo-deny` is not installed. |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain is not installed. |
| macOS GPUI run / Instruments frame-time profile / IME smoke | **not-run** | Sandbox is not a macOS GUI runtime. |
| `unzip -t /mnt/data/inkvault-iteration-12-result.zip` | **passed after packaging** | Archive integrity verified; see final artifact. |

The available command probe returned: `cargo: MISSING`, `rustc: MISSING`, `rustfmt: MISSING`, `just: MISSING`, `cargo-deny: MISSING`.

## Exact build / run commands

Run these from the extracted repository root on the macOS development machine with the pinned Rust toolchain:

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

## Manual verification

1. Focus/unfocus one-line and multi-line fenced code blocks: geometry/corners/spacing must remain stable and there must be exactly one language/COPY group.
2. With a proportional editor font, use lines beginning with 4/8/12 literal spaces. Guide positions must match actual 4/8/12 source-space advances; soft-wrapped continuation rows must not gain fake guides.
3. On a long note with minimap Always on, profile continuous scroll separately from edit bursts. Steady-state scroll should reuse the same base minimap texture while only the viewport thumb moves. Resize and move between normal/Retina DPI to exercise texture-key rebuilds.
4. Verify minimap whitespace/word texture against the document. Character-level glyph texture is not an Iteration 12 acceptance gate.
5. `Cmd+P` empty: recent files appear immediately; on an upgraded Iteration 11 session, existing file view-state history should seed recents before new frecency accumulates.
6. Type a mixed query: commands first, files/folders second, indexed content later. Move selection before FTS completes and verify late results do not jump the selection.
7. Verify `Cmd+1..5`/`Ctrl+1..5` execute displayed top commands while plain digits remain text input.
8. Tab a Markdown file and a folder; verify FILE/FOLDER breadcrumb and scoped content results. Esc or empty-Backspace exits scope. Repeat with `_`, `%`, `^` in a real folder name.
9. Activate a content hit and verify the note opens at the current-source-resolved match.
10. Use files/commands/queries, quit normally, relaunch and verify frecency order persists. Rename a note/folder and verify file history follows the new path.
11. Exercise non-ASCII and IME input in Spotlight. Any mismatch should be fixed by promoting Spotlight to the shared GPUI platform-input contract, not by adding a second ad-hoc IME implementation.

## Known limitations

- Native Rust type checking, clippy/tests/build and real GPUI rendering are not verified in this sandbox.
- Minimap character-level pattern fidelity (VS Code-style precomputed tiny glyph texture) is deferred until the base cached-image path is profiled; source-run/whitespace fidelity is implemented now.
- Spotlight path matching still uses the existing Nucleo matcher in the fast UI phase; content FTS is the asynchronous source. If a very large vault profile shows path polling itself causes perceptible stalls, it can move behind a dedicated cancellable source task without changing the section/result contract.
- Spotlight input is still routed through the existing workspace key handler rather than a reusable one-line GPUI `InputHandler` editor. Full IME/composition/selection parity is therefore a native-known follow-up.
- The OpenRouter/LLM mini-agent and warm-summary memory are not implemented in Iteration 12. They are intentionally deferred until the deterministic picker is native-tested and require the safety/cost/edit-preview architecture described in the supplied research.
- No native frame-time numbers are claimed yet. The architectural minimap fix removes per-segment scene construction from steady-state paint, but actual FPS improvement must be measured on the target macOS hardware.

## What matters for the next iteration

First run this Iteration 12 artifact on macOS and keep three pieces of evidence: (1) build/clippy/test output, (2) Instruments or equivalent frame-time comparison with minimap Off vs Always during pure scrolling and an edit burst, and (3) one Cmd+P field-test video/screenshot including a late content update, Tab scope and IME. Those results should determine whether Iteration 13 starts with a profile-driven character-pattern minimap layer or with promoting Spotlight input/list navigation to the reusable GPUI picker/InputHandler contract; the agent should remain behind those correctness/performance gates.
