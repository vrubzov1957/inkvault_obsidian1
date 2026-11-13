# InkVault iteration 112 worklog

- Date opened: 2026-11-13
- Task: the 15-item batch in the user's iteration-112 brief (Windows build, Git sidebar scroll,
  unavailable-image badge, table spell-check alignment, `$` and emphasis parsing, nested emphasis,
  list-item emphasis, i18n gaps, new-window vault opening, vault-specific Git settings/tabs,
  vault spelling dictionary, image compression/download, Git ignore prompt, ignored-file dimming,
  code-block font size and temporary zoom).
- Status legend: **done**, **partial** (what remains is named), **not done**.

## Status at a glance

| # | Item | Status | Test coverage |
|---|---|---|---|
| 0 | Windows build (`error-111.log`) | done | script exercised in both directions by hand |
| 1 | Git sidebar scroll reset | done | none (UI timer; reasoning in §1) |
| 2 | Unavailable-image badge, small-image canvas | done | none (visual) |
| 3 | Table spell-check underline alignment | done | none (GPUI layout) |
| 4 | `$` open/close rules | done | `display_map_golden::dollar_math_follows_the_hugging_and_escaping_rules` |
| 5 | Nested bold/italic | done | `nested_emphasis_tests` (3) |
| 6 | `**` at the start of a multi-line list item | not done | — |
| 7 | i18n gaps | partial | `i18n_catalog.py --check` |
| 8 | Open vault in new vs current window | done | none (window lifecycle) |
| 9 | Vault-specific Git settings and tabs | not done | — |
| 10 | Vault-specific spelling dictionary | done | `spelling::tests` (3) |
| 11 | Image compression + download to media | not done | — |
| 12 | Git "Ignore" + settings advice | done | none |
| 13 | Dim Git-ignored files | done | none (visual) |
| 14 | Code font size + temporary zoom | done | `session::tests::the_code_font_offset…` |

## 0. Windows build (`error-111.log`) — **done**

**Landed.** `scripts/cargo_toolchain.sh --run` calls `ensure_openssl_perl` before `exec cargo`: on
MINGW/MSYS/CYGWIN it requires a Perl that can run `-MLocale::Maketext::Simple`, prepends
`/c/Strawberry/perl/bin` (or `c/bin`) when it is installed but off PATH, and otherwise prints the
`winget install StrawberryPerl.StrawberryPerl` command and exits 1. `README.md` lists the
prerequisite beside the Visual Studio Build Tools. Verified on this machine in both directions:
with Strawberry on PATH (`cargo 1.99.1`), and with a PATH that has no Perl at all (the script
reports the Strawberry location it picked).

**Root cause.** `rusqlite 0.41.0` with `bundled-sqlcipher-vendored-openssl` builds OpenSSL from
source; `openssl-src` runs a Perl build script. macOS ships a full Perl; Windows does not, and Git
for Windows' stripped Perl dies at `Locale::Maketext::Simple`. The dependency stays vendored; the
prerequisite is made explicit and discoverable instead.

## 1. Git sidebar jumps to the top every 2–3 s — **done**

**Landed.** The `GitResult::Changes` arm no longer touches the list. The render's count sync is the
single place the row count is installed, and it saves/restores `logical_scroll_top`:

```rust
let top = self.git_changes_list.logical_scroll_top();
self.git_changes_list.reset(rows.len());
self.git_changes_list.set_logical_scroll_top(top);
```

**Root cause.** `git_change_rows` always emits two section headers, so `item_count()` must be
`changes.len() + 2`. The old arm compared it with `changes.len()`, always found a mismatch, and
called `reset`, which scrolls to the top. Every 2 s refresh repeated it.

**Why no test.** The reset lived in a GPUI event handler behind a timer and a real repository; the
invariant itself (`count == rows.len()`, count sync only in render) is now structural, not a
computed value that a unit test could pin without inventing a fake list.

## 2. Unavailable image: `IMAGE` label cannot be edited — **done**

**Landed.** `editor_render.rs`:

- The failed state is a **badge**: min width `IMAGE_BADGE_MIN_WIDTH` (220 px), `rounded_md`,
  1 px `BORDER`, `BG_CODE`, label on the left and the 20 px `</>` control on the right. The row
  takes the badge's height, so following elements move instead of overlapping.
- The source strip is still added *above* the picture/badge when `</>` is pinned, and the badge
  keeps its `</>` button, so the source can always be collapsed again.
- A ready picture whose width is below `SMALL_IMAGE_CANVAS_WIDTH` (96 px) is drawn in a box at
  least that wide; the control pill sits at the box's right edge, clear of the picture, and the row
  reserves the box's width so later text starts where it would after a wider image.

**Not verified visually.** No screenshot was taken; the change is layout-only and compiles.

## 3. Table cell spell-check underline uses left alignment — **done**

**Landed.** `EditorTextLayout::row_rects(range, align)` shifts each row rectangle by the same
`align_width - row_width` GPUI's own `paint` uses for `TextAlign::Center`/`Right`.
`aligned_range_row_rects` forwards the cell's alignment, and `decoration_layers_aligned` is used by
the table cell, so the spelling wave (and find/selection bands, which share the rects) sits under
the glyphs. The old `decoration_paint_overlay` wrapper was removed rather than kept as a second
entry point with no alignment.

**Why no test.** The rects are produced by GPUI's shaped-line layout, which needs a real text
system; a unit test would assert our copy of the formula against itself.

## 4. `$` open/close behaviour — **done**

Existing projection already implemented the rules; this iteration pinned them with a test instead
of changing them:

- opens only before a non-space, closes only after a non-space (`$ x$`, `$x $` are prose);
- never crosses a line (projection is per line);
- skipped inside a code span — and, after item 5 made delimited bodies recursive, code spans are
  explicitly flat so `` `$a$` `` stays code;
- `\$` is a literal dollar;
- math next to `**` does not steal the other's delimiters.

Test: `dollar_math_follows_the_hugging_and_escaping_rules` (golden suite).

## 5. Nested bold/italic — **done**

**Root cause.** `project_delimited` pushed the whole body as **one** run with the outer style, and
closed `**` on the first two stars of the trailing `***`. `**bold *title***` therefore painted
`*title` inside bold, and the last star as literal text.

**Landed.**

- `find_closing_delimiter` walks byte offsets (skipping non-char-boundaries) instead of
  `match_indices`, so overlapping candidates exist. For `**`, when the candidate run is `***` and
  the body already holds an odd number of stars, the outer strong takes the run's **last** two and
  leaves the first to the inner emphasis. `**a***` still closes on the first two, leaving `*`
  literal, as CommonMark does.
- The body is **projected recursively** (`project_inline` with the body style), so inner markers are
  consumed by inner constructs. Code spans opt out and stay flat.
- `TextStyleId::StrongEmphasis` was added: a run inside a strong run has to carry both weights, and
  one id cannot. Rendering maps it to bold + italic with the strong colour; the minimap counts it as
  accent ink.

Tests: `crates/core/tests/nested_emphasis_tests.rs` — the brief's sentence (bold body, italic title,
no visible stars), `***both***`, and `**a***`.

## 6. `**` at the start of a list item is not parsed — **not done**

**Root cause identified.** The brief's sample is emphasis that spans **three source lines**:

```
1.  **MVP: … вместимость
    одного DGS ….** 50–64 — следующий
```

`project_inline` is called per line, and `find_closing_delimiter` cannot see past the line end. The
opening `**` therefore stays literal on line 1 (no bold, stars visible). The caret oddity on `1.`
is the same per-line model meeting the list marker: the marker's bytes are collapsed while the rest
of the inline offsets are already computed for the line.

Fixing it means projecting inline runs across a paragraph's lines (state carried between line
builds, and reveal spans that may cross a newline), not a local change. Left undone rather than
half-done; the sample is recorded here as the repro.

## 7. i18n gaps — **partial**

**Landed.** `Indexed {indexed}/{total} notes` and `· {failed} unreadable` are `tr_args` ids with
Russian entries (816 ids in the catalog, `i18n_catalog.py --check` passes). The item-12/14 strings
are translated as well.

**Deferred by the user:** the markdown-cleanup plugin's summary and warnings are guest free text
(`crates/markdown-cleanup/src/lib.rs`: `"Partial cleanup"`, `"{name}: {} source edit(s)"`). The
plugin ABI has no message-id contract, so localising them means designing one — explicitly out of
scope this iteration per the user's instruction.

**Not reproduced:** no `"Renamed … Not committed yet"` literal exists. The closest real string is
`GitRenameReason::Untracked` → `tr("it is not committed to Git yet")`, which is translated and
composed into a notice. If the reader still sees the English form, it is a different build or a
path outside `crates/app/src`; nothing was changed blindly.

## 8. Open a vault in a new window or in the current one — **done**

**Landed.** `bootstrap::open_workspace_window` is the public wrapper over `open_workspace` with
`owns_main_window_state = false`. The dock menu's recent-vault actions use it (`open_recent_vault`
→ `request_vault_in_new_window`), and the vault manager (`landing.rs`) does too. The corner vault
selector and in-window prompts keep `request_vault_switch` — current window. An encrypted container
needs its password before a window can exist, so that case reports
`Encrypted vaults open in the current window` instead of opening a passwordless frame.

## 9. Vault-specific Git settings and tabs — **not done**

`VaultSession` (tabs, per-file cursor/scroll, sort modes) is saved in the vault's **cache directory**
(`load_vault_session(cache_dir)`), not inside the vault, so it does not travel with the notes.
Git settings are global `AppSettings`. Moving both into `<vault>/.inkvault/settings.json` (with the
global file as defaults) touches settings migration, the Git worker's scheduling and the session
schema; it was not started this iteration.

## 10. Vault-specific spelling dictionary — **done**

**Landed.** `<vault>/.inkvault/spelling.txt`, one word per line, written atomically.
`AppSettings::vault_spelling_dictionary` (off by default) decides whether it is read and whether
"Add to dictionary" writes there.

- `spelling/mod.rs`: `vault_dictionary_path/lines/dictionary`, `add_to_vault_dictionary`,
  `claimed_words_with_vault(root, enabled)`. With the option off the vault file is never read.
- `spelling/worker.rs`: `ReplaceVaultDictionary(Option<UserDictionary>)` is coalesced with the
  existing batch; the merged dictionary is rebuilt **once per batch that changes a dictionary**, not
  per keystroke, and `None` clears it on a vault switch.
- Workspace: the initial claimed set includes the vault's words; `refresh_spelling_dictionary`
  re-reads both; Editor → **Vault dictionary** toggles it; the settings window's
  `apply_to_workspace` already refreshes the pass, so a toggle takes effect immediately.

Tests: path shape, add/idempotence with lowercased file content, and "claimed only when enabled"
(`spelling::tests`, 3 tests).

## 11. Image compression on paste and "download to media" — **not done**

Neither part exists in this tree: `store_pasted_image` writes the clipboard bytes unchanged, and
there is no "download to media" menu item for remote images (only the localisation pass that
rewrites remote targets to local files when the reader allows the network). The `image` crate is
built with `png/jpeg/webp/gif`: WebP decoding exists, AVIF does not, and the crate has no AVIF
encoder. Not started rather than shipping a half-pipeline.

## 12. Git sidebar "Ignore" and settings advice — **done**

**Landed.** The initialise card has a grey `Ignore` button (`git-init-vault-ignore`) beside the
accent `Initialize Git`. It sets the vault-local
`VaultPresentationSettings.git_setup_prompt_dismissed`, persists it through the normal metadata
write, and shows `Git can be initialized later in Settings`. The card is suppressed for that vault
only. Settings → Files and links already has the "Version history (Git)" row: it offers
`Initialize` when the vault has no repository, `Download Git` plus OS-specific guidance when Git is
missing, and the LFS choice — that row predates this iteration and was left as it was.

## 13. Dim Git-ignored files in the file tree / flat list — **done**

**Landed.** Both `render_tree` and `render_flat_files` look up `git.ignored_paths` and paint the
name in `TEXT_MUTED`; a row that is both ignored and selected still shows the selection band. The
set is empty while Git is off or probing, so the feature is invisible without a repository.

## 14. Code-block font size + temporary zoom — **done**

**Landed.** `AppSettings::code_font_size_offset` (points, default 0, normalised to whole points in
−6..12; `NaN` repairs to 0). It is added to the editor font size for code only, then clamped. The
Editor settings section has a − / value / + / reset row.

`code_block_zoom: HashMap<(DocumentId, usize), f32>` lives on the window, never persists, and is
moved by `−` / `+` buttons left of COPY on each fenced block; returning to 1.0 drops the entry. The
buttons stop propagation so pressing them does not move the caret.

Tests: default, rounding, clamp and `NaN` (`session::tests::the_code_font_offset…`).

## Checks log (2026-11-13)

| Command | Result |
|---|---|
| `cargo check -p inkvault-core --locked` | pass |
| `cargo check -p inkvault-app --locked` | pass — one pre-existing `TRAFFIC_LIGHT_DRAG_ID` dead-code warning |
| `cargo fmt --all -- --check` | pass (after `cargo fmt --all`) |
| `cargo clippy -p inkvault-core -p inkvault-app --all-targets --locked` | pass — same single warning; run without `-D warnings` |
| `cargo test -p inkvault-core --lib` | pass — 264 passed, 2 ignored |
| `cargo test -p inkvault-core --test nested_emphasis_tests` | pass — 3 |
| `cargo test -p inkvault-core --test display_map_golden` | pass — 61 |
| `cargo test -p inkvault-core --locked -- --skip format8_provider --skip a_storage_read` | pass — every remaining core integration test |
| `cargo test -p inkvault-app --bin inkvault spelling::tests` | pass — 4 |
| `python scripts/i18n_catalog.py --check` | pass — 816 ids, 1 catalog |
| `bash scripts/source-audit.sh` | pass (re-run once; the earlier triple run was a mistake) |

**Two core integration tests fail for reasons unrelated to this work, and were confirmed failing
on untouched modules:**

- `cryptomator_provider::format8_provider_*` — `SyncIncomplete` from the vendored oxcrypt provider
  (`crates/core/tests/cryptomator_provider.rs`); no file in this iteration touches oxcrypt or
  cryptomator.
- `file_io::a_storage_read_reports_the_same_mtime_and_size_a_scan_does` — Windows mtime
  granularity; storage was not touched.

They are reported as failures, not as passes. The full `cargo test -p inkvault-core` therefore does
not go green on this machine; the suites above were run with `--skip` to get a complete signal for
the crates that changed.
