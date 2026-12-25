<p align="center">
  <img src="assets/icon.png" alt="InkVault" width="96">
</p>

<h1 align="center">InkVault</h1>

<p align="center">
  <strong>A native Markdown vault editor for people who want Obsidian compatibility without Electron.</strong><br>
  Live Preview, local Git history, encrypted vaults and an editor whose caret, wrapping and key handling are built in-house.
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.100-000.svg?logo=rust" alt="Rust 1.100"></a>
  <img src="https://img.shields.io/badge/UI-GPUI%200.3.9-000000.svg" alt="GPUI 0.3.9">
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Platforms">
  <img src="https://img.shields.io/badge/license-BUSL--1.1-blue.svg" alt="License: BUSL-1.1">
</p>

<p align="center">
  <img src="assets/screenshot.webp" alt="InkVault" width="940">
</p>

InkVault is a native desktop Markdown editor built in Rust on GPUI, the UI framework behind Zed. It opens an ordinary folder of Markdown and images, keeps the source byte-identical, and adds the parts usually split across Obsidian, Simplenote, Zed and Sublime Text: a vault tree, a flat note list, a command palette, Live Preview, local Git history, encrypted vaults and an in-process spell checker.

There is no Electron, no Node.js and no JavaScript runtime. The UI is GPU-rendered, the editor is Rust, and the vault remains a folder you own.

## Why InkVault

- **The editor is the product.** Caret movement, selection, soft wrapping, hit-testing, IME composition, key handling and virtualized scrolling are implemented in-house instead of delegated to a framework text field. That is the hard part — and the reason the typing feel is controlled down to the pixel.
- **Obsidian-compatible, byte-preserving.** Live Preview hides Markdown syntax while reading, but the file on disk stays the original bytes. The same vault opens in Obsidian and shows the same source. Paste from Google Docs, Word, the browser or VS Code is converted with byte-level parity against Obsidian.
- **Git as a time machine, not a workflow.** Background auto-commits, rename-aware history, external deletions rescued into `.inkvault/trash/`, and optional Git LFS for media. No account, no sync server, no “commit” ceremony.
- **Own the data, not the server.** A vault is plain Markdown on disk. Git is the local safety net, not a sync service; the same files stay readable and editable in any other tool, and nothing fragile sits in the critical path between a keystroke and a saved note.
- **Encryption is first-class.** A `.inkvault` container uses Cryptomator Format 8 with scrypt key derivation and SQLCipher for session state. Search, images, history, Read Aloud and file moves work inside an encrypted vault; decrypted paths never reach diagnostics, and the search cache fails closed.
- **Three shells, one app.** Standard, Code (Sublime-like) and Notes (Simplenote-like) profiles change chrome, list density, minimap, line numbers and status readouts without rewriting your settings.

Most desktop frameworks give you a text field and call it an editor. InkVault implements the caret, soft wrapping, hit-testing, IME composition and key handling itself; `floem-editor-core` supplies only cursor and rope primitives. That is where the non-obvious bugs live — and where the typing feel comes from.

The architecture follows from those constraints: changes must land on the fly and feel reliable, while the vault stays local and portable. The correction path is custom and guarded, autosaves are fingerprinted, and history is local. Git removes most data-loss cases without a server; Markdown keeps the vault portable if you ever want to leave.

## What it does

| Area | Details |
|---|---|
| Editor | Custom caret and selection, multiple cursors, soft wrapping, IME composition, UTF-16-safe offsets, virtualized scroll, minimap, pointer hit-testing and a project keymap |
| Markdown | Tree-sitter Markdown, source-preserving Live Preview, tables, formulas, images, links, footnotes and Obsidian-compatible paste |
| Shell | Vault tree or flat two-line note list, tabs, command palette, bottom status bar, floating sidebars and per-vault file view |
| Git | Timed auto-commits, manual commits, rename history, trash as `git mv`, external-delete rescue and optional Git LFS |
| Encryption | Cryptomator Format 8 containers, scrypt, SQLCipher session state, fail-closed search cache, full feature parity inside the vault |
| Search | SQLite FTS5 + BM25, Nucleo fuzzy navigation, wrong-layout and typo tolerance, `/` exact phrase, regex find and replace |
| Spelling | In-process platform checker (`NSSpellChecker` on macOS), bundled Hunspell dictionaries, ~0.1 s fixed cost and ~0.27 s for a 14 KB mixed note, one-gesture correction with a fast guarded replacement and a single undo |
| Plugins | Wasmtime 48 + WASI P2, host-owned UI, declarative capability policy; bundled `markdown-cleanup` and `read-aloud` |
| Read Aloud | System voices, Edge/Gemini/OpenAI, local VoxCPM2/OmniVoice over a loopback server, seek timeline and media-key integration |
| Themes / i18n | Five theme families in light and dark, contrast-tested per variant; Russian UI with English fallback |

## Architecture

```text
crates/app              GPUI shell, editor, keymap, themes, platform integration
  ├─ crates/core        vault model, document, BLAKE3, encryption adapter
  ├─ crates/search-index SQLite FTS5 + BM25, Nucleo, Smart Search v2
  ├─ crates/plugin-runtime Wasmtime component host, WIT, capability policy
  └─ crates/markdown-cleanup Reference transform plugin

Editor: floem-editor-core cursor/rope primitives + InkVault caret, wrapping,
        hit-testing, key handling, IME, shaping, paint and scroll.
Storage: Markdown on disk; SQLite/SQLCipher for derived state.
```

The app is five crates, not one `main.rs`. Domain and document logic do not depend on GPUI; the UI composes them.

## Platforms and status

| Platform | Package |
|---|---|
| **macOS** (Apple Silicon) | `.dmg` / portable `.zip`; ad-hoc signed, Gatekeeper needs **Open** on first launch |
| **Windows** x86_64 | Portable `.zip`; unsigned, SmartScreen needs **Run anyway** |
| **Linux** x86_64 | `.tar.gz`; built from the same tree |

The build is shaped by almost-daily use on a real vault: hundreds ADRs and more than thousand tests so far. The project is source-available under the Business Source License 1.1 and under active development; expect rough edges outside the reference macOS build.

## Build and run

Requirements: Rust 1.100 (pinned by `rust-toolchain.toml`), `just`, and the platform toolchain.

```bash
git clone https://github.com/vrubzov1957/inkvault_obsidian1.git
cd inkvault_obsidian1
just bootstrap
just dev                 # dev build
just dev -- ~/Notes      # open a vault directly
```

Windows additionally needs Visual Studio Build Tools (C++ and Windows SDK) and Strawberry Perl; `scripts/cargo_toolchain.sh` checks both before Cargo runs.

```bash
just test                # workspace tests
just check               # compile + lint gates
just package-macos       # .app + .dmg + portable .zip
just package-windows     # portable folder + .zip
just package-linux       # .tar.gz
just package-current     # package for the host OS
```

Packaging details: [`docs/release/cross-platform-packaging.md`](docs/release/cross-platform-packaging.md).

## Documentation

- [Project history](docs/HISTORY.md)
- [Foundation handbook](docs/architecture/inkvault-implementation-foundation-handbook-v1.md)
- [Obsidian compatibility research](docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md)
- [Shell profiles handbook](docs/architecture/inkvault-ui-shell-profiles-implementation-handbook-v1.md)
- [Architecture decisions](docs/adr/)
- [Iteration reports](docs/iteration_reports/)
- [Build verification](docs/build/verification.md)

## License

InkVault is **source-available**, not Open Source, under the
**Business Source License 1.1** (SPDX: `BUSL-1.1`). The complete terms are in
[`LICENSE`](LICENSE).

- Free for personal, educational, research and non-commercial use.
- Free for internal business use by one organisation with up to three (3) users.
- No use to offer a competing commercial product or hosted service.
- On **2030-10-19** this version converts to the **GNU GPL v3.0 or later**
  (`GPL-3.0-or-later`).

Third-party crates, the GPUI framework and the vendored `oxcrypt-core` provider keep their
own licences; the release build ships the generated third-party notices alongside the
application (`just licenses`).

Source code: <https://github.com/vrubzov1957/inkvault_obsidian1>.

<p align="center">
  <strong>InkVault</strong><br>
  Your text, your files, your machine.
</p>
