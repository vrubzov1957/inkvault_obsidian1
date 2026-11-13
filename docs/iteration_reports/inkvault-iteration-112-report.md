# InkVault iteration 112 report

## Status

**Status: PARTIAL — 11 of 15 items landed, 1 partial, 3 not started**

- Date: 2026-11-13
- ADR: [0254](../adr/0254-iteration-112-nested-inline-styles-and-a-vault-dictionary.md)
- Worklog: `docs/working/inkvault-iteration-112-worklog.md`
- Tests added: `crates/core/tests/nested_emphasis_tests.rs`, plus golden and unit tests named below

This report is deliberately explicit about what is **not** done. Three brief items (6, 9, 11) are
unimplemented, one (7) is partial by the user's own scope decision, and the rest landed with the
verification listed at the end.

## Summary

The Windows build is fixed at its real cause: the vendored OpenSSL build needs a full Perl, which
Windows does not ship, and the toolchain script now verifies Strawberry Perl (or prepends it) with
one actionable message when it is missing. macOS is untouched: the check runs only under
MINGW/MSYS/CYGWIN and changes no pins.

The editor fixes are led by nested emphasis, which needed a projection change rather than a regex:
delimited bodies are now projected recursively and a triple-star close gives its last two stars to
the outer strong, so `**… *The Colonists***` renders bold-with-italic and no stray asterisk. That
introduced a new combined text style and exposed a regression risk in code spans (`$…$` inside
backticks briefly became math), which is covered by a test. `$` rules were already correct and are
now pinned by tests instead of changed.

Git, spelling, settings and window lifecycle items (1, 8, 10, 12, 13, 14) are implemented as
described in the worklog; the table-spell-check, image-badge and ignored-file changes are
compile-verified but not visually verified in this run.

## Landed, by item

1. **Git sidebar reset** — the per-refresh `ListState::reset` in `GitResult::Changes` is gone. The
   render's count sync (which knows about the two header rows and preserves
   `logical_scroll_top`) is the only place the count is installed.
2. **Unavailable-image badge** — a bordered, rounded 220 px-minimum badge with a 20 px `</>`
   control that stays available while the source is expanded; a picture narrower than 96 px gets a
   wider canvas so its controls sit beside it, and the row reserves that width.
3. **Table underline alignment** — `row_rects` takes the cell's `TextAlign` and shifts rectangles by
   the same offset GPUI paints with; the spelling wave, find matches and selection share it.
4. **`$` rules** — verified: hugs its formula, same line only, literal when escaped, skipped inside
   code spans, harmless next to `**`. Tests added.
5. **Nested emphasis** — recursive inline projection + triple-run closing + `StrongEmphasis`, mapped
   to bold+italic and accent ink. Tests added for the brief's sentence, `***both***`, `**a***`.
8. **New vs current window** — `bootstrap::open_workspace_window` backs the dock menu's recent
   vaults and the vault manager; the corner selector and in-window prompts keep the current-window
   path. Encrypted vaults report that they open in the current window rather than creating a frame
   that cannot decrypt.
10. **Vault dictionary** — `.inkvault/spelling.txt`, off by default, merged in the spelling worker
    once per dictionary-changing batch, written when "Add to dictionary" is used with the option on,
    toggled in Editor settings. Unit tests cover the path, idempotent add and claimed-word gating.
12. **Git Ignore** — grey button beside Initialize, stored per vault in
    `presentation.git_setup_prompt_dismissed`, with the corner notice pointing at Settings.
13. **Ignored files dimmed** — `git.ignored_paths` paints muted names in both the tree and the flat
    list.
14. **Code font size and zoom** — global point offset (−6..12, whole points, NaN→0) plus a
    non-persisted per-block `(document, block)` zoom with − / + controls left of COPY. Unit test for
    the setting normalisation.

### The Windows build (0)

`scripts/cargo_toolchain.sh --run` checks `perl -MLocale::Maketext::Simple` on Windows, prepends
Strawberry Perl when it is installed but not on PATH, and otherwise exits with
`winget install StrawberryPerl.StrawberryPerl`. README documents the prerequisite. Verified with and
without Perl on PATH.

## Partial

7. **i18n** — host strings `Indexed {indexed}/{total} notes`, `· {failed} unreadable`, the item-12
   notice and item-14 settings strings are translated (catalog check: 816 ids). The markdown-cleanup
   plugin's `"Partial cleanup"` / `"37 source edit(s)"` are guest free text with no message-id
   contract; per the user's instruction plugin localisation is deferred. No literal
   `"Renamed … Not committed yet"` exists in the tree — the real, already-translated string is
   `it is not committed to Git yet` composed into a notice.

## Not done

6. **`**` at the start of a multi-line list item** — the brief's sample has emphasis spanning three
   source lines. `project_inline` runs per line, so the opening `**` never sees its closing pair and
   stays literal. Supporting it means carrying inline state across a paragraph's lines and allowing
   reveal spans to cross a newline — a paragraph-projection change, not a local fix. Root cause and
   repro are recorded in the worklog.
9. **Vault-specific Git settings and tabs** — `VaultSession` is written to the vault's cache
   directory, not into the vault, and Git settings are global. Both need a vault settings file with
   the global file as defaults plus migration; not started.
11. **Image compression / download to media** — pasted bytes are stored unchanged and there is no
   download-to-media menu entry. `image` has WebP decode but no AVIF encode/decode in this build;
   the pipeline needs a re-encode step (long side ≤1536, lossless WebP for alpha) plus UI, and was
   not started rather than shipped half-working.

## Verification

| Check | Result |
|---|---|
| `cargo check -p inkvault-core --locked` | pass |
| `cargo check -p inkvault-app --locked` | pass (one pre-existing dead-code warning) |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy -p inkvault-core -p inkvault-app --all-targets --locked` | pass, same warning |
| `cargo test -p inkvault-core --lib` | 263 pass, 2 ignored |
| `cargo test -p inkvault-core --test nested_emphasis_tests` | 3 pass |
| `cargo test -p inkvault-core --test display_map_golden` | 61 pass |
| `cargo test -p inkvault-app --bin inkvault spelling::tests` | 4 pass |
| `python scripts/i18n_catalog.py --check` | 816 ids, pass |
| `scripts/source-audit.sh` | pass |

**Failures that are not from this iteration and remain visible:**

- `cryptomator_provider::format8_provider_creates_reopens…` and
  `…rejects_a_wrong_passphrase…` fail with `SyncIncomplete` in the vendored oxcrypt provider.
- `file_io::a_storage_read_reports_the_same_mtime_and_size_a_scan_does` fails on Windows timestamp
  granularity.

Neither module was modified here, and they are reported as failures — not skipped in silence.

## Limitations

- No screenshots or manual interaction checks: the image badge/canvas, dimmed rows and table wave
  are compile-verified only. The user's environment is where these need a look.
- The full workspace build (`--workspace --all-targets`) was not completed in this session; the
  edited crates were checked individually, and the plugin crates were not built.
- Item 1 has no automated test; its invariant is now structural (single count-sync point).
