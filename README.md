# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A normal vault remains an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative vault metadata for identity plus bounded presentation/language/manual-order state. Search indexes and other derived caches stay outside the vault.

**Iteration 28 status:** the Rust/GPUI foundation includes stable rename cache identity, Git-aware rename/history continuity, progressive Smart Search on the existing Nucleo + SQLite FTS5 authority, and the staged Automation API host preview. Smart Search now has a persisted **Loose search** preference in Settings: enabled mode allows conservative typo and RU/EN keyboard-layout recovery (including the `gjhn` → `порт` acceptance case), while disabled mode is strictly literal. The minimap sticky window reuses raster textures across small scroll deltas to keep scrolling on the cached render path. The public interactive Automation ABI remains intentionally gated by the accepted lifecycle/host-call criteria rather than being exposed prematurely.**

The first reference plugin is `plugins/markdown-cleanup`. Its runtime-independent engine, tiny Rust SDK and WIT contract are included in the repository so a community author can build a component, install the compiled package from disk and run it through the same public-shaped path. Production/community release activation is still gated by ADR-0006 and the macOS P0 signing/notarization/performance evidence; this source artifact does not claim that gate has passed.

## Current vertical slice

- launcher and native Open Vault flow;
- Obsidian-like activity rail and collapsible Markdown/image tree with persistent 180–480 px resize, deterministic sort modes and drag-activated per-vault Manual sibling ordering;
- recent-vault switcher plus a reference-shaped vault manager; successful switching replaces the current workspace only after durable-save gating;
- reference-shaped Settings with remembered section, virtualized installed-font selector, bundled PT Sans/PT Mono defaults, Inter/JetBrains Mono alternatives, Default/Code-like font presets, optional tabs/source-visible/full-width editor modes, sidebar/status/tree-sort controls and interface/tree/editor font sizes;
- navigation-flow tabs with per-flow Back/Forward stacks; the tab strip is presentation-only, optional, and hidden by default;
- tree context operations for New Note/New Folder/Rename/Move/Move to Trash/Reveal;
- source-preserving Markdown Live Preview with semantic active-line styling, caret/selection, fenced-code treatment and inactive typographic unordered-list bullets;
- Obsidian-style virtual filename title integrated into the first virtual editor row so it aligns and scrolls with the text; ordinary-vault titles support shaped-text caret placement/rename with the complete validated stem and watcher reconciliation remaps scan-local file identities after rename;
- smart Markdown list Enter handling, Tab/Shift+Tab indentation, plus Cmd/Ctrl formatting actions for bold, italic, strikethrough, inline code and heading levels 1–3;
- 500 ms autosave with expected-base fingerprint checks, durable tab-close flush and explicit conflict states;
- identity-preserving app-known rename/move reconcile for files and folder descendants, including watcher delete/create echo normalization after a local rename and caret-visible horizontal scrolling for long inline tree rename text;
- Git-aware file rename preflight for files with existing history, offering cancel, plain filesystem rename or a serialized `git mv` + path-limited rename commit while preserving unrelated staged state;
- per-file cursor/top-visible editor position in atomically replaced `session.json`, coalesced to one-second writes with a 200-entry LRU;
- conditional floating scroll-to-top control plus rounded draggable tree/editor scroll-position thumbs; the virtual editor uses stable logical progress and measured visible rows instead of a shifting partially-measured pixel maximum;
- filesystem watcher/reconcile model;
- Nucleo filename Quick Open;
- SQLite FTS5 `unicode61` + BM25 background indexing over display filename/title/relative path/body, safe privileged final-token prefix retrieval, conservative RU/EN layout recovery and typo suggestion/one-shot fallback, plus two-line global-search results/current-source jump and coalesced active-note yellow match highlighting;
- Spotlight **Search current file** scope entered with Tab/Enter: typing only highlights matches in the current note and never navigates between them;
- versioned settings/session persistence including recent vaults, sidebar width, status-bar preference and the last visited Settings category;
- vault-local cold-start presentation snapshot for selected theme, UI/tree/editor/code typography, sidebar visibility and focused-editor restore path; real native main-window fullscreen/restore bounds stay installation-local in `system-state.sqlite`;
- vault-root Git MVP with explicit initialization, async file/path/revision-scoped status, durable-save-gated file-only commit, bounded history popup, dated read-only preview and non-committing restore;
- persisted global reading mode plus an asynchronous bounded Canvas/quad minimap with Off/Auto/Always and width settings;
- experimental local WASM Component plugins with Settings install/enable/disable/remove, bounded serial execution, host preview/apply and activity-rail commands;
- a tiny Rust `DocumentTransform` SDK plus the buildable `plugins/markdown-cleanup` reference plugin;
- system-opened UTF-8 text files through a selectable app-managed **Temporary files** workspace with 64 MiB/binary guards, opaque durable mirrors, metadata-owned display/search names and original source-language semantics (Markdown/plain/code inferred from the external extension), left-side status/discard controls, move-safe external-path metadata, unsourced debounced autosave/Save As and outward-save fingerprint conflicts; package-level `.md`/`.markdown` association is intentionally deferred until repeated native open events are routed safely;
- diagnostics, manual-only cross-platform CI/package workflows, portable archives, and macOS `.app`/DMG packaging/release recipes.

## Start

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

Or run the application without a vault path and choose a folder. The first open creates `.inkvault/vault.json` inside the chosen vault. This directory is ignored by InkVault's note scanner and never contains the FTS database.


## Build and install the example plugin

```bash
cd plugins/markdown-cleanup
just setup
just test
just build
```

Then open **Settings → Community Plugins → Install local plugin**, choose the generated `dist` directory (or `dist/markdown-cleanup.wasm`), enable it and open a Markdown note. The left activity-rail icon now opens a host-owned mode chooser; select **Clean Markdown: Partial** or **Clean Markdown: Full**, then review the synchronized complete-file before/after preview before Apply. Large cleanup outputs are coalesced into bounded edit batches before crossing the component boundary. See `plugins/markdown-cleanup/README.md` and `sdk/rust/README.md` for the small authoring contract.

## Bundled fonts

InkVault ships a native font pack so a clean machine gets the intended typography without
installing system fonts first: PT Sans is the UI/tree/editor default and PT Mono is the code
default. Inter Variable and JetBrains Mono Variable remain bundled, selectable alternatives. The
TTF payloads are embedded into the binary and registered through GPUI's own `TextSystem`; SIL OFL
1.1 notices live under `crates/app/assets/fonts/`. Installed host families discovered through the
platform font catalog remain selectable as well.

## Development checks

```bash
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
./scripts/source-audit.sh
```

`source-audit.sh` is deliberately only a source/package consistency check. It does not prove that Rust compiles or that GUI/runtime gates pass.

`just clean` resets this workspace's own crate artifacts while keeping the compiled dependency graph (gpui, wasmtime, objc2, …), which is the cheap way to force the five members to rebuild from scratch. `just clean-full` also removes the whole `target/` tree, including all dependency artifacts and the standalone plugin and SDK build trees.

See `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` for architectural authority, `docs/architecture/inkvault-foundation-research-v2.md` for supporting research, `docs/architecture/inkvault-git-integration-research-v1.md` for the Git integration design and safety contract, `docs/architecture/inkvault-minimap-research-v1.md` for the VS Code-like minimap research/implementation plan, and `docs/build/verification.md` for the current gate/check status.

For packaging and checksum-verified portable GitHub installation, see `docs/release/cross-platform-packaging.md`. Opening one or more regular file paths on the command line uses the managed external-file workspace from ADR-0010; opening a directory keeps the ordinary vault flow.

## Safety model

InkVault never treats watcher events as truth. Before replacing a note, the save worker compares the current on-disk BLAKE3 fingerprint with the base fingerprint of the edit session. A mismatch becomes a visible conflict rather than a silent overwrite. Symlinked notes are not editable in this MVP.
