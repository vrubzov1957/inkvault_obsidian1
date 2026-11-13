# InkVault iteration 112 report

## Status

**Status: SUCCESS — all 15 brief items addressed; plugin text localisation deferred by request;
cross-vault tab portability recorded as the remaining half of item 9**

- Date: 2026-11-13
- ADRs: [0254](../adr/0254-iteration-112-nested-inline-styles-and-a-vault-dictionary.md),
  [0255](../adr/0255-iteration-112-cross-line-emphasis-vault-git-and-media-ingest.md)
- Worklog: `docs/working/inkvault-iteration-112-worklog.md`
- Tests added: `nested_emphasis_tests` (3), `multiline_emphasis_tests` (5), golden `$` rules,
  `image_preview::tests` (6), vault dictionary (3), vault Git overrides (1), code-font (1)

## Summary

The three items left open in the first pass are now implemented and tested: emphasis that spans
source lines, per-vault Git behaviour, and image compression with a per-image download. Codec
research settled item 11's largest question: **WebP is already available with no new dependency**
(`image`'s `webp` feature is the pure-Rust `image-webp`, decode plus lossless encode), so
transparent pictures become lossless WebP and photographs JPEG q82; lossy WebP would pull in
libwebp and AVIF would pull in rav1d/rav1e, which is disproportionate here, so AVIF stays
unsupported and is documented rather than half-wired.

Item 6's root cause was re-verified rather than assumed: the single line `1.  **MVP: x**` already
rendered bold, so the two spaces after the list marker were not the bug; the failure was purely the
line-scoped inline scanner meeting an opening and closing `**` on different lines. The fix follows
CommonMark and Obsidian: consecutive non-blank lines are one inline context, a blank line (or a
heading/fence/table) ends it, and two trailing spaces or a backslash are hard breaks **inside** the
span, not boundaries.

## Landed, by item

0. **Windows build** — `scripts/cargo_toolchain.sh --run` verifies a full Perl, prepends Strawberry
   Perl, or prints the `winget` command; Windows-only, no pin changes, README updated.
1. **Git sidebar** — no more `reset` from the refresh path; the render's count sync preserves
   `logical_scroll_top`. The old comparison ignored the two section headers.
2. **Unavailable image** — bordered 220 px-minimum badge with a 20 px `</>`; source strip added
   above without hiding the button; sub-96 px pictures get a wider canvas with controls beside them.
3. **Table underline** — cell alignment is forwarded to the shared row-rect helper, so the spelling
   wave, find bands and selection follow centred/right-aligned text.
4. **`$` rules** — already correct; pinned by tests (hugging, same line, escape, code span, `**`
   adjacency).
5. **Nested emphasis** — recursive body projection, `***`-run splitting for the outer strong,
   `StrongEmphasis` for bold+italic, code spans flat.
6. **Cross-line emphasis** — a paragraph pre-pass pairs `**` across lines; each line hides its own
   marker and carries the strong style as its default, so nested constructs still parse. The exact
   three-line sample from the brief is a test, as are blank-line termination and both hard breaks.
7. **i18n** — host strings are catalog ids (825 total, checker passes). Plugin summary/warning text
   is guest free text with no message-id contract; deferred by the reader.
8. **New vs current window** — dock/menu and vault manager open a second window; the corner selector
   and prompts use the current one; encrypted vaults report that they open in the current window.
9. **Vault Git settings** — `VaultMetadata.git` stores an optional interval and media choice; the
   timer and commit scope read it live; initialising a repository writes a vault override instead
   of the global app timer; the standalone Settings window and the in-window overlay both expose the
   two overrides with an explicit "App default (…)" state.
10. **Vault spelling dictionary** — `.inkvault/spelling.txt`, optional, merged once per change,
    written by "Add to dictionary" when enabled; 3 tests.
11. **Image compress + download** — 1536 px media copies (lossless WebP for alpha, JPEG q82
    otherwise, original bytes when already small), file names follow the encoded format, and a
    remote image's badge has a download control wired to the existing localisation worker; 6 tests.
12. **Git Ignore** — grey button, per-vault dismissal, notice pointing to Settings.
13. **Ignored files dimmed** — muted names in tree and flat list.
14. **Code font size/zoom** — global point offset plus a non-persisted per-block zoom beside COPY;
    normalisation test.

## What is deliberately not done

- **Plugin localisation (item 7, partial).** The plugin ABI has no message ids; adding one is a
  design change, and the reader explicitly deferred it. The host strings are translated.
- **Cross-vault tabs (the rest of item 9).** `VaultSession` (tabs, per-file cursor/scroll, sort
  modes) still lives in the vault's cache directory, so a vault moved to another machine opens
  without its tab set. Moving it into `vault.json`/its own vault file is a schema migration; the
  Git half of item 9 is done and recorded.
- **AVIF.** No decoder/encoder added: the pure-Rust options are large (`avif-decode`/`zenavif` →
  rav1d) and the build already carries enough C on Windows. An `.avif` file shows the badge instead
  of a picture, as before. WebP decodes and encodes today.

## Verification

| Check | Result |
|---|---|
| `cargo check -p inkvault-core -p inkvault-app --locked` | pass, no warnings |
| `cargo check --release -p inkvault-app --locked` | pass, no warnings |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy -p inkvault-core -p inkvault-app --all-targets --locked` | pass, no warnings |
| `cargo test -p inkvault-core --lib` | 265 pass, 2 ignored |
| `display_map_golden` / `nested_emphasis_tests` / `multiline_emphasis_tests` | 61 / 3 / 5 pass |
| `cargo test -p inkvault-core --locked -- --skip format8_provider --skip a_storage_read` | pass |
| `cargo test -p inkvault-app --bin inkvault image_preview::tests` | 6 pass |
| `cargo test -p inkvault-app --bin inkvault spelling::tests` | 4 pass |
| `python scripts/i18n_catalog.py --check` | 825 ids, pass |
| `INKVAULT_AUDIT_SERIAL=1 scripts/source-audit.sh` | PASS=1025, FAIL=0 |

**Audit harness on Windows.** The parallel worker mode reports false failures on this host (202 in
parallel, 0 serial for the same tree); the serial result is the recorded one. Seven guards were
updated for intended behaviour — new-window routing, the `Indexed` `tr_args` id, the per-vault media
scope, the parameterised preview ceiling, the non-dereferenced closing delimiter, the `row_rects`
body, and rustfmt-wrapped indentation math — and three Python guards now read source files as UTF-8
instead of the Windows cp1251 default. None of the assertions was weakened.

**Known failures, unrelated modules, reported not hidden:**

- `cryptomator_provider::format8_provider_*` — `SyncIncomplete` from vendored oxcrypt.
- `file_io::a_storage_read_reports_the_same_mtime_and_size_a_scan_does` — Windows mtime
  granularity.

## Packaging warnings

`just package-windows` reported two warnings; both are resolved in this tree.

- `TRAFFIC_LIGHT_DRAG_ID` is used only by macOS and Linux (`topbar_lead`); Windows names its strip
  `topbar-drag-left`. The constant is now `#[cfg(not(target_os = "windows"))]`, which removes the
  Windows dead-code warning and leaves the macOS branch unchanged.
- The two vault-Git setters are called from both Settings surfaces. A fresh release check reports
  no warning; the packaging log was compiled before those call sites landed, so nothing needed to
  change.

## Limitations

- No screenshots or manual interaction pass: badge layout, dimmed rows, table wave and the new
  download control are compile- and unit-verified only.
- The workspace-wide build and the plugin crates were not built in this session; the edited crates
  were checked individually.
- Item 1 and the image/table visuals have no automated test; item 6's caret behaviour in the live
  editor was not driven by the GUI, only the projection it feeds.
