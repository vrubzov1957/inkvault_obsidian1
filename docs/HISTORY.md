# Project history

Engineering history of InkVault, written on 2026-12-13 from the git log, ADRs, iteration
reports and the maintainer's account. It records how the product changed and what broke,
not what is planned next.

## At a glance

- **First commit:** 2026-09-03, `init: bootstrap phase`.
- **Current build:** `0.1.121`, iteration 121, 224 commits.
- **Stack:** Rust 2024 (1.99), GPUI 0.3.9, Tree-sitter Markdown, SQLite FTS5, SQLCipher,
  Wasmtime 48; Git history is local.
- **Scale:** 5 crates, ~158k lines of Rust, 290 ADRs, 1,467 tests.
- **License:** source-available under BUSL-1.1, converting to GPL-3.0-or-later on 2030-10-19.
- **Platforms:** macOS, Windows and Linux packages are produced from one tree; macOS is
  the reference build.

## Lineage: the note-taking projects before InkVault

InkVault did not start from nothing. The Dev workspace contains several earlier attempts,
and each one answered a different part of the same question.

| Period | Project | Stack | What it was |
|---|---|---|---|
| 2024-09 → 2025-05 | `simplenote-python1` | Python 3.12, Flet, Electron, FastAPI | A multi-frontend Simplenote-style app with authentication and a server |
| 2025-04 → 2025-05 | `simplenote_python1` | Python 3.12, PyQt5/PySide6, FastAPI, SQLAlchemy, SQLite | A desktop note app with local SQLite and sync; the Qt/PySide attempt |
| 2025-12 | `pyside_test1`, `pyside_test2`, `pyside_converter_test1` | PySide6, QSS | UI experiments, not note apps — practice in building polished Qt chrome |
| 2026-06 | `quiet_notes1` | Wails v2, Go 1.22, Svelte 4, SQLite, TypeScript | Simplenote-like UI, Obsidian-compatible files, Apple Notes-style background sync |
| 2026-09 → now | **InkVault** | Rust 1.99, GPUI, SQLite/SQLCipher, Wasmtime | A native Markdown vault editor with a custom editor, Git history, encrypted vaults and plugins |

The stated goals for InkVault were three at once: build a more convenient tool, ship a real
project rather than a demo, and get serious Rust practice. The earlier Python and Wails
projects supplied the product intuition; InkVault supplied the native engine.

Two constraints shaped the architecture from the start:

- **Latency and feel.** The editor and the correction path had to respond on the fly and
  feel reliable. That ruled out delegating the text field to a framework and made the
  caret, soft wrapping, IME, key handling and guarded replacement first-class engineering.
- **Data ownership.** The vault had to remain plain Markdown, readable and editable by
  other tools, with history that does not depend on a server. Git was the answer: local,
  inspectable, and effective against most data-loss cases. The server was explicitly not
  the source of truth.

Everything else — encryption, search, plugins, profiles — had to fit inside those two
constraints.

## Timeline

| Date | Event | Evidence |
|---|---|---|
| 2026-09-03 | Bootstrap; vault, tree, tabs, source editor, Live Preview, autosave and FTS5 | first commits, iterations 1–2 |
| 2026-09-03 → 2026-10-01 | Obsidian-shaped shell; Git MVP, minimap, themes, TTS, plugin platform | iterations 3–54 |
| 2026-10-02 | The mode rail moves into a full-width bottom bar (Zed-style) | ADR-0054, iteration 55 |
| 2026-10-06 | Shell toggles and readouts move into the bottom bar | ADR-0056, iteration 57 |
| 2026-10-13 | Flat two-line note list, bold name and preview (Simplenote-style) | ADR-0088, iteration 67 |
| 2026-10-17 | Three shell profiles: Standard, Code, Notes | ADR-0094, iteration 74 |
| 2026-10-27 | Encrypted vaults: Cryptomator Format 8, SQLCipher, fail-closed search | iterations 99–101 |
| 2026-10-28 | README rewritten around Markdown, Rust and the Obsidian use case | git log |
| 2026-11-10 | GPUI 0.3.9 pinned as a port, not a rewrite | iteration 111 |
| 2026-12-04 → 2026-12-06 | Packaging, CI and release checks; `0.1.121` | iterations 118–121 |

## Phase 1 — an Obsidian-shaped vault

The first shell followed Obsidian's layout because that is the workflow the maintainer
already had: a vault is a folder, the left side is a tree, documents open in tabs, and
Live Preview hides syntax without changing the file.

The foundation research is explicit that the first version should be “a local Markdown
vault with UX close to Obsidian, but with a native editor and low latency on large
vaults” — not “Obsidian with another UI”. That distinction mattered: the vault format is
compatible, the editor and shell are not a clone.

The first month delivered the load-bearing pieces:

- vault metadata in `.inkvault/vault.json`, with derived caches outside the vault;
- a Markdown/image tree, tabs and a source editor with source-preserving Live Preview;
- 500 ms autosave with a BLAKE3 base fingerprint and explicit conflict states;
- Nucleo Quick Open and SQLite FTS5/BM25 search;
- a Git MVP, minimap, themes, Read Aloud and a plugin platform.

## Phase 2 — the Simplenote flat list

Obsidian's tree is good for a structured vault and bad for a diary. The Notes workflow
wanted a flat, chronological list with a bold name and a one-line preview, like Simplenote.

Iteration 67 added exactly that as an opt-in two-line mode (ADR-0088): the name in bold on
the first line, a preview read off the UI thread, the row control on the first line, and a
separator between rows. It later became the default list for the **Notes** shell profile.

This was the first clear sign that InkVault was not going to be a single-shell Obsidian
clone: different kinds of writing wanted different chrome around the same vault.

## Phase 3 — a Zed-like bottom bar

The Zed influence is visible in two decisions:

- iteration 55 (ADR-0054) moved the vertical mode rail out of the sidebar and into a
  **full-width bottom bar**;
- iteration 57 (ADR-0056) moved the shell toggles and readouts into that bar, so the
  sidebar, right pane, history and page controls describe themselves where they live.

That gave the shell one status surface instead of controls scattered across the top bar.
Iteration 74 (ADR-0094) turned the result into three built-in profiles — Standard, Code
and Notes — stored per vault and applied as a non-destructive overlay.

The current shell (see the screenshot) is the end of that line: minimal chrome, the note
list on the left, the document in the centre, and a bottom bar with save state, word and
character counts, panel toggles and media controls.

## Phase 4 — the hard subsystems

The visible shell is the easy part. Most of the engineering is in four subsystems that
conventional desktop frameworks hide behind a `TextField` or a library call.

### The editor

InkVault uses `floem-editor-core` for cursor and rope primitives, but everything the user
feels is implemented in the app: caret geometry, selection, soft wrapping, hit-testing,
key handling, IME composition, UTF-16-safe offsets, shaping, paint layers and virtualized
scrolling.

That work produced a long tail of non-obvious defects:

| Defect | What it looked like | Fix |
|---|---|---|
| Unbounded cursor history | A live process reached ~1 GB; 12 million 32-byte selection blocks plus 304–720 KB selection buffers were retained by undo snapshots | Bounded history (16 entries) and snapshots that drop the dependency's write-only history |
| IME composition | Marked-text replacements could enter the undo stack or be committed by a guarded edit | A pre-composition snapshot; guarded edits refuse while a composition is open |
| Backwards selection | Paste and `Enter` were refused instead of replacing the selection | Iteration 78 |
| Caret cost | A 2 MB line made caret movement expensive | Caret-independent decorations; ~0.2 ms per move (iteration 109) |
| Decoration paint | Decorations were laid-out boxes, so lines moved under the cursor | A separate paint layer (iteration 86) |
| Scrollbar extent | The thumb was sized from visible source lines, so soft-wrapped paragraphs changed its speed and size | Document-wide visual-row extent (ADR-0288, iteration 121) |

The lesson is the one the README states: a text field is not a widget. It is a product
surface, and its edge cases are the product.

### Spelling and correction

The first implementation bridged to macOS spelling through `osascript -l JavaScript`.
It cost 331 ms before a single word was examined. Iteration 84 replaced it with an
in-process `NSSpellChecker` (ADR-0115): roughly 0.10 s fixed cost, and a 14 KB mixed note
in about 0.27 s. Bundled Hunspell dictionaries cover non-Apple platforms; correction is a
one-gesture popup with a fast, guarded replacement and a single undo entry, not an
invisible rewrite.

### Git as local history

Git is not sync and not a workflow the reader has to manage. Iterations 82–85, 93 and
104–106 built the model:

- timed auto-commits and manual commits;
- deletion as a commit into `.inkvault/trash/` via `git mv`, so `git log --follow` works;
- rescue of deletions made in Finder or another editor;
- rename-aware history, including renames with uncommitted edits;
- optional Git LFS for images and media.

Git was chosen because it removes most data-loss cases without a server: the history is
local, inspectable and survives the app. Markdown is the other half of the same bet —
the vault stays portable and editable in any other tool.

### Encrypted vaults

Iterations 99–101 made encryption a first-class vault, not a second mode:

- Cryptomator Format 8 container, scrypt key derivation and SQLCipher session state;
- logical paths in the UI, decryption only in memory;
- search, images, Read Aloud and moves work inside the container;
- the search cache is fail-closed, and diagnostics never contain decrypted paths;
- a normal vault cannot be silently initialised over an encrypted one.

### Search and plugins

Smart Search v2 combines FTS5/BM25 with Nucleo, wrong-layout and typo tolerance, and an
exact-phrase `/` mode. Plugins are Wasmtime 48 components with WASI P2, a declarative
capability policy and host-owned UI; the bundled `markdown-cleanup` and `read-aloud`
plugins are the reference implementations.

## The dogfooding loop

The maintainer uses a real vault **almost daily**. The loop is simple and repetitive:

```text
use the app on real notes
        ↓
notice a bug, a papercut or an idea
        ↓
write an iteration + ADR
        ↓
implement, test, package
        ↓
keep using it
```

That is why the project reached 121 iterations and 290 ADRs in roughly three months: the
roadmap was not a feature list, it was the next thing that felt wrong while writing. The
same loop explains the scope: encrypted vaults, Git LFS, Read Aloud and three shell
profiles were not a plan from day one; they were answers to real use.

## Current state

- **Version:** `0.1.121` (iteration 121).
- **Code:** 5 crates, ~158k lines of Rust.
- **Process:** 290 ADRs, 224 commits, 1,467 tests.
- **Packages:** macOS `.dmg`/`.zip`, Windows portable `.zip`, Linux `.tar.gz`.
- **Signing:** macOS is ad-hoc signed (Gatekeeper needs **Open** on first launch); Windows
  is unsigned (SmartScreen needs **Run anyway**).
- **License:** source-available under BUSL-1.1, converting to GPL-3.0-or-later on 2030-10-19.

## Lessons

1. **A text field is a product.** Caret, wrapping, IME and hit-testing are where the feel
   lives; delegating them to a framework is a decision, not a default.
2. **Byte parity is a feature.** Keeping the Markdown source untouched is what makes the
   vault portable and the Live Preview trustworthy.
3. **Encryption must be complete.** A vault that loses search or images when locked is a
   second-class vault; feature parity is the requirement.
4. **Git should be invisible until needed.** Auto-commits and trash-as-commit make history
   useful without turning writing into version-control work.
5. **Almost-daily dogfooding beats a big roadmap.** The best iteration list is the one you
   discover while using the build.
6. **Native integration beats bridges.** Replacing the JXA spelling bridge with an
   in-process AppKit call removed 331 ms of latency and a whole class of failures.
7. **ADRs keep a fast codebase explainable.** 290 decisions are the memory of why the
   editor behaves the way it does.
8. **Portability is the exit hatch.** Markdown plus local Git means the vault survives the
   app; that is a product feature, not a backup detail.

## Sources

- Git history and tags in this repository.
- `docs/adr/` (especially 0012, 0054, 0056, 0088, 0094, 0115, 0288).
- `docs/architecture/inkvault-foundation-research-v2.md`,
  `docs/architecture/inkvault-ui-shell-profiles-implementation-handbook-v1.md`.
- `docs/iteration_reports/`, `CHANGELOG.md`, `docs/build/verification.md`.
- Prior projects: `../simplenote-python1`, `../simplenote_python1`, `../quiet_notes1`,
  `../pyside_test1`, `../pyside_test2`.
