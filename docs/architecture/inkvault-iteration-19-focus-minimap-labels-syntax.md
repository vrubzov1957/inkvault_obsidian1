# InkVault — Iteration 19 UI follow-up: focus shell, minimap/scrollbar, labels and code syntax

**Date:** 2026-09-06  
**Baseline:** `inkvault-iteration-18-result-fixed.zip`  
**Reference-only:** `nexus_v130.zip` (no source copied)

## 1. Scrollbar authority after target-host feedback

The first Iteration 19 pass copied Nexus's GPUI pixel scrollbar contract for thumb position/drag.
That was the wrong authority for InkVault. On the target host the thumb could reach an edge while
the editor/minimap continued moving, because `ListState::max_offset_for_scrollbar()` is derived from
currently measured virtual-row geometry and changes as cold variable-height Markdown rows are
discovered. A minimap overview can drift independently, but that must never influence the editor
scrollbar.

The corrected model uses **physical source-document lines** as the stable coordinate space:

- `DisplayMap::source_line_count` is invariant for a document revision;
- each visual block exposes the source-line interval it presents; Reading mode may map many source
  lines to one visual paragraph block;
- thumb position is `top_source_units / (total_source_units - visible_estimate)` and is independent
  from minimap follow-window position;
- dragging maps the target source line back to the current visual block;
- GPUI `scrollbar_drag_started()` / `scrollbar_drag_ended()` remain lifecycle hooks, but
  `scroll_px_offset_for_scrollbar()`, `max_offset_for_scrollbar()` and
  `set_offset_from_scrollbar(...)` are no longer position authority.

Nexus still remains a useful reference: its timeline has a different, stabilized chunk/row geometry
and can safely use the GPUI pixel handle. The runtime report here demonstrates why copying that one
mechanism into InkVault's variable-height Markdown surface was not transferable. This also restores
the earlier InkVault design rule that minimap projection and editor scrollbar coordinates are
separate systems.

## 2. Focused editor composition

The `WorkspaceBlockFocus` state machine remains transient and unchanged. The Editor target's shell
profile is adjusted after target-host testing:

- keep the editor toolbar (back/forward/Git, title, scroll-to-top, reading, focus button);
- hide activity rail/file tree, tab strip and status bar;
- never reserve or render the minimap while focused, regardless of `MinimapMode::Always`;
- replace the normal 48 px topbar with a 36 px drag/traffic-light guard. The GPUI/macOS titlebar is
  still transparent and the configured native traffic-light position remains untouched.

This gives the editor essentially the whole application surface without putting content under the
macOS window controls. It is intentionally module focus, not OS fullscreen.

## 3. Minimap proportions

The previous 88 px default made the overview visually dominant next to the real editor. The new
default is 48 px, bounded to 40–96 px. The exact legacy 88 px default migrates to 48 px; other
custom values are preserved subject to the new bounds.

The 83-column projection also no longer stretches text cells across 100% of the minimap width.
Text paints inside 12.5% horizontal gutters on each side, closer to the editor's centered readable
column. Fenced-code background remains almost full-width and uses a slightly elevated overview
surface (`MINIMAP_CODE_BG`) so code regions remain easy to see even in the narrower map.

## 4. Lightweight fenced-code language highlighting

InkVault already had a dependency-free, visible-row lexical highlighter using cached `regex`
patterns. Iteration 19 expands that tier to common fence aliases without adding a parser/runtime:

- Rust, JavaScript/TypeScript;
- Java, C, C++, C#, Go, Kotlin, Swift, PHP;
- Python, Ruby;
- shell;
- JSON, YAML, TOML;
- SQL, Lua;
- HTML/XML/CSS/Markdown.

It highlights comments, strings, numbers and common keywords. Unknown languages stay plain instead
of guessing. This is intentionally a cheap readability layer, not compiler-grade semantic syntax.

### Alternatives checked

**Tree-sitter highlight** is the preferred future grammar-quality tier if fidelity becomes a core
requirement. The current Rust/Java/Python grammar crates expose `HIGHLIGHTS_QUERY`, and
`tree-sitter-highlight::HighlightConfiguration` consumes language + highlight/injection/local
queries. Primary references:

- <https://docs.rs/tree-sitter-highlight/latest/tree_sitter_highlight/struct.HighlightConfiguration.html>
- <https://docs.rs/tree-sitter-rust/latest/tree_sitter_rust/>
- <https://docs.rs/tree-sitter-java/latest/tree_sitter_java/>
- <https://docs.rs/tree-sitter-python/latest/tree_sitter_python/>

The trade-off is a grammar crate/bundle per supported language plus highlight configuration/cache
management. That is reasonable for a curated optional pack, but it is unnecessary weight for the
requested basic coloring in this 1–2 maintainer scope.

**syntect 5.3.0** provides broad/high-quality Sublime syntax support and documents editor caching,
but its default feature set includes the Oniguruma path and bundled syntax/theme machinery; its
pure-Rust `fancy-regex` option has material debug-mode performance caveats. Primary references:

- <https://docs.rs/crate/syntect/5.3.0/features>
- <https://docs.rs/crate/syntect/5.3.0/source/Readme.md>

Decision for Iteration 19: keep the zero-new-dependency lexical tier in core. If user demand shows
that grammar fidelity matters more than binary/build scope, add a small measured tree-sitter
language pack rather than silently pulling a broad syntax bundle into the editor hot path.

## 5. Finder-style file/folder color labels

ADR-0008 records persistence. Labels are sparse application UI metadata and therefore live in:

`ProjectDirs::data_local_dir()/vaults/<vault_key>/decorations.json`

—not in the vault. The map is keyed by vault-relative path, follows observed rename/move prefixes,
and is pruned on delete/trash. Writes are atomic and coalesced. The tree context menu offers clear
plus seven colors; the row shows a fixed-size dot immediately after a short clipped name (and keeps
the dot available when a long name consumes the row).

This follows the handbook rule that required InkVault metadata must not be injected into a user's
portable vault.

## 6. Reading mode line-break semantics

The target behavior is CommonMark-style rendered paragraphs rather than one visual row per source
line. CommonMark 0.31.2 defines an ordinary line ending inside a paragraph as a **soft line break**;
a renderer may show that soft break as a space. Two or more trailing spaces, or a backslash before
the line ending, create a **hard line break** (except at the end of a block). Leading spaces on the
line after a hard break are ignored. CommonMark also parses block structure before inline content,
so headings, list items, block-quote containers, fences/rules and blank-line paragraph boundaries are
resolved structurally before soft/hard inline line-break presentation. Primary reference: <https://spec.commonmark.org/0.31.2/#hard-line-breaks> and
<https://spec.commonmark.org/0.31.2/#soft-line-breaks>.

Iteration 19 implements this only in the read-only projection:

- editing/Live Preview stays physical-source-line addressable;
- Reading mode merges plain paragraph continuation lines with a source-addressable replacement
  space;
- two trailing spaces and a trailing backslash hard-break marker are hidden and keep a visual row boundary;
- blank lines and new headings/list items/fences/rules remain separate blocks; repeated `>` quote lines
  and an immediately following CommonMark lazy continuation line stay in the open quote paragraph;
- fenced code remains exact physical rows;
- session/toggle/minimap/scrollbar anchors are mapped through physical source lines, so changing
  presentation does not change document identity or scroll authority.

This is deliberately a narrow projection upgrade, not a second full Markdown parser dependency. It
keeps the current 1–2 maintainer scope and can later be replaced by a shared block parser if tables,
nested containers or other CommonMark/GFM block fidelity becomes a product requirement.

## 7. Focus icon and scroll-to-top interaction

The editor-focus control now follows the same visual contract as Reading mode: no persistent border
or button fill, inactive muted icon, active accent-colored icon. The asset is reduced to the two
diagonal arrows requested (down-left and up-right) with compact arrowheads.

Scroll-to-top remains in the editor toolbar and uses a short ~126 ms ease-out animation (nine 14 ms
steps). A generation token makes repeated clicks supersede the previous animation. The final frame
commits the same top/session state as the old immediate jump; animation is presentation only.

## Runtime verification still required

This artifact environment does not contain Rust 1.98/cargo/rustfmt/just or a macOS GPUI runtime.
The source changes therefore require native `just check` plus GUI smoke for focus/traffic lights,
minimap sizing and wheel/drag, bottom-scrollbar continuity, label persistence/rename/trash, and
Java/Rust/Python fence coloring.
