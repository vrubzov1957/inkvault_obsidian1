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
| 1 | Git sidebar scroll reset | done | none (UI timer; invariant is structural) |
| 2 | Unavailable-image badge, small-image canvas | done | none (visual) |
| 3 | Table spell-check underline alignment | done | none (GPUI layout) |
| 4 | `$` open/close rules | done | `display_map_golden::dollar_math_…` |
| 5 | Nested bold/italic | done | `nested_emphasis_tests` (3) |
| 6 | Cross-line emphasis in a list item | done | `multiline_emphasis_tests` (5) |
| 7 | i18n gaps | partial (plugin text deferred by request) | `i18n_catalog.py --check` |
| 8 | Open vault in new vs current window | done | none (window lifecycle) |
| 9 | Vault-specific Git settings | done (interval + media; tabs not done) | `vault_git_overrides_are_optional_and_round_trip` |
| 10 | Vault-specific spelling dictionary | done | `spelling::tests` (4) |
| 11 | Image compression + download to media | done (WebP/JPEG; AVIF deferred) | `image_preview::tests` (6) |
| 12 | Git "Ignore" + settings advice | done | none |
| 13 | Dim Git-ignored files | done | none (visual) |
| 14 | Code font size + temporary zoom | done | `session::tests::the_code_font_offset…` |

## 0. Windows build (`error-111.log`) — **done**

`scripts/cargo_toolchain.sh --run` calls `ensure_openssl_perl` before `exec cargo`: on
MINGW/MSYS/CYGWIN it requires a Perl that can run `-MLocale::Maketext::Simple`, prepends
`/c/Strawberry/perl/bin` (or `c/bin`) when it is installed but off PATH, and otherwise prints
`winget install StrawberryPerl.StrawberryPerl` and exits 1. README lists the prerequisite.

**Why it was needed.** `rusqlite 0.41.0` with `bundled-sqlcipher-vendored-openssl` builds OpenSSL
from source, and `openssl-src` runs a Perl build script. macOS ships a full Perl; Windows does not,
and Git for Windows' stripped Perl dies at `Locale::Maketext::Simple`. The dependency stays
vendored; the missing prerequisite is now explicit. The check never runs on macOS and no pin moves.

## 1. Git sidebar jumps to the top every 2–3 s — **done**

The `GitResult::Changes` arm no longer touches the list. `git_change_rows` always emits two section
headers, so the old `item_count() != changes.len()` comparison always mismatched and called `reset`.
The render's count sync is the single place the count is installed, and it saves and restores
`logical_scroll_top`.

## 2. Unavailable image: `IMAGE` label cannot be edited — **done**

`editor_render.rs`: the failed state is a bordered, rounded badge at least 220 px wide with the
label on the left and a 20 px `</>` control on the right; the row takes the badge's height, so the
text after it moves. The source strip is added above the badge when pinned and the badge keeps its
button, so it can always be collapsed. A ready picture narrower than 96 px is drawn in a canvas at
least that wide, with its control pill beside it rather than over it, and the row reserves that
width.

## 3. Table cell spell-check underline uses left alignment — **done**

`EditorTextLayout::row_rects(range, align)` shifts each rectangle by the same
`align_width - row_width` GPUI's `paint` uses for `TextAlign::Center`/`Right`.
`aligned_range_row_rects` forwards the cell's alignment, and `decoration_layers_aligned` is used by
the table cell, so the spelling wave (and find/selection bands) sit under the glyphs.

## 4. `$` open/close behaviour — **done**

Already correct; this iteration pinned it with tests: opens only before a non-space, closes only
after a non-space, never crosses a line, is skipped inside a code span (enforced explicitly now that
delimited bodies recurse), `\$` is literal, and math next to `**` does not steal the other's
delimiters. Test: `dollar_math_follows_the_hugging_and_escaping_rules`.

## 5. Nested bold/italic — **done**

`project_delimited` now projects its body recursively, and closing `***` gives its **last** two
stars to the outer strong when the body holds an odd inner star (`**bold *title***`); `**a***` keeps
the CommonMark reading (strong `a` + literal `*`). `TextStyleId::StrongEmphasis` carries bold+italic
(rendered bold, italic, strong colour; minimap accent). Code spans opt out and stay literal, so
`` `$a$` `` is code. Tests: `nested_emphasis_tests`.

## 6. Cross-line emphasis in a list item — **done**

**Verified root cause.** The single line `1.  **MVP: x**` already rendered bold; the two spaces
after the list marker were not the bug. The three-line sample failed because `project_inline` is
line-scoped: the opening `**` never met its closing pair, so both stayed literal.

**Landed.** `classify_carried_emphasis` walks each paragraph (consecutive non-blank, non-fence,
non-table, non-heading lines), pairs `**` markers that hug their text and do not belong to a `***`
run, and records an opening marker on one line, a continued body on the middle lines and a closing
marker on the last. `project_line_carried` hides the marker like a same-line pair (a caret touching
it reveals it) and uses the carried style as the line's default, so nested constructs still parse.

**What ends a span, per CommonMark 0.31.2 §6.9 and Obsidian's help/issue reports:** a blank line
(new paragraph), a heading, a fence or a table. Two trailing spaces and a trailing backslash are
**hard breaks inside** the paragraph and do **not** end emphasis; the tests pin both. An unclosed
pair at a paragraph end stays literal. Tests: `multiline_emphasis_tests` (5), including the exact
reported sample, the blank-line boundary, both hard breaks and the single-line list regression.

## 7. i18n gaps — **partial (plugin text deferred by request)**

`Indexed {indexed}/{total} notes`, `· {failed} unreadable`, the Git Ignore notice, the code-font
labels, the vault Git rows and the image-download control are catalog ids with Russian entries
(825 ids, `i18n_catalog.py --check` passes). The markdown-cleanup plugin's own summary and warnings
are guest free text (`"Partial cleanup"`, `"{name}: {} source edit(s)"`) and the plugin ABI has no
message-id contract; localising them needs that contract, which the reader explicitly deferred.

No `"Renamed … Not committed yet"` literal exists. The real string is
`GitRenameReason::Untracked → tr("it is not committed to Git yet")`, already translated and composed
into a notice.

## 8. Open a vault in a new window or in the current one — **done**

`bootstrap::open_workspace_window` backs the Dock menu's recent vaults and the vault manager; the
corner selector and in-window prompts keep `request_vault_switch`. An encrypted container needs its
password before a window can exist, so that case reports
`Encrypted vaults open in the current window`.

## 9. Vault-specific Git settings — **done (interval and media; tabs not done)**

`VaultMetadata.git` is a new additive, defaulted `VaultGitSettings`:
`auto_commit_interval_minutes: Option<u32>` and `auto_commit_media: Option<bool>`; `None` follows
the app setting, `Some` overrides it per vault. It is written into `vault.json`, so the choice
travels with the vault.

- `WorkspaceWindow::vault_auto_commit_interval_minutes()` / `vault_auto_commit_media()` are read at
  every timer tick, so a change takes effect on the next one.
- Initialising a repository now writes the vault override (60 minutes) instead of rewriting the
  global app timer.
- Both the standalone Settings window and the in-window Settings overlay have rows for the two
  overrides; the value names the app default when inherited, so "inherited" and "set to the same
  number" are distinguishable. Writes go through the workspace that owns the metadata and persist
  immediately.
- **Tabs are not done.** `VaultSession` still lives in the vault's cache directory, not inside the
  vault; moving the whole session schema is a separate migration and is recorded as the remaining
  half of the item.

Tests: `vault_git_overrides_are_optional_and_round_trip` covers the old-file default, the round trip
and "override wins, including explicit 0".

## 10. Vault-specific spelling dictionary — **done**

`<vault>/.inkvault/spelling.txt`, one word per line, written atomically.
`AppSettings::vault_spelling_dictionary` (off by default) decides whether it is read and whether
"Add to dictionary" writes there. `ReplaceVaultDictionary(Option<UserDictionary>)` is coalesced with
the existing worker batch; the merged dictionary is rebuilt once per batch that changes a dictionary
and `None` clears it on a vault switch. `claimed_words_with_vault` is the pass's claimed set; with
the option off the vault file is never read. Editor settings has the toggle.

Tests: path shape, idempotent add with a lowercased file, claimed-word gating (3).

## 11. Image compression and "download to media" — **done (WebP/JPEG; AVIF deferred)**

**Codec decision.** `image` is already built with `webp`, i.e. the pure-Rust `image-webp` crate:
WebP **decode** and **lossless encode** are already in the binary, no new dependency. Lossy WebP
would need libwebp (C build) and AVIF would need `avif-decode`/`zenavif` (rav1d, hundreds of
thousands of lines) or `ravif` for encoding; both are too heavy for this iteration, so AVIF is
documented as unsupported and not added.

- `media_copy` re-encodes a pasted picture to at most **1536 px** on the long side: transparency →
  lossless WebP (PNG fallback), everything else → JPEG q82. A picture that already fits keeps its
  own bytes. Undecodable input or an encoder refusal falls back to the original bytes.
- `store_pasted_image` compresses before the name loop, names the file after the resulting format
  and deduplicates against the compressed bytes.
- Inline `.webp` already decodes; `DECODABLE_IMAGE_EXTENSIONS` and `decodable_extension` were
  checked and already list it.
- A remote image's `IMAGE · preview unavailable` badge now carries a download control next to `</>`.
  It starts the same localisation worker used by the note prompt, which fetches the image(s) into
  `media/` and rewrites the links.

Tests: `image_preview::tests` (6), including the 1536 cap for JPEG and lossless WebP, alpha
survival, and a small picture left untouched.

## 12. Git sidebar "Ignore" and settings advice — **done**

The initialise card has a grey `Ignore` beside the accent `Initialize Git`. It sets the vault-local
`VaultPresentationSettings.git_setup_prompt_dismissed`, persists it and shows
`Git can be initialized later in Settings`. Settings → Files and links already has the version
history row with initialize/download/LFS guidance; it was left as it was.

## 13. Dim Git-ignored files — **done**

Both `render_tree` and `render_flat_files` read `git.ignored_paths` and paint the name in
`TEXT_MUTED`; the row still opens, drags and renames.

## 14. Code-block font size + temporary zoom — **done**

`AppSettings::code_font_size_offset` (points, default 0, whole points in −6..12, NaN→0) applies to
code only. `code_block_zoom` on the window is keyed by `(document, block)`, never persisted, and is
moved by `−`/`+` buttons left of COPY; returning to 1.0 drops the entry. Tests: default, rounding,
clamp, NaN.

## Checks log (2026-11-13)

| Command | Result |
|---|---|
| `cargo check -p inkvault-core -p inkvault-app --locked` | pass — no warnings |
| `cargo check --release -p inkvault-app --locked` | pass — no warnings (the packaging build had reported two) |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy -p inkvault-core -p inkvault-app --all-targets --locked` | pass — no warnings |
| `cargo test -p inkvault-core --lib` | 265 passed, 2 ignored |
| `cargo test -p inkvault-core --test display_map_golden` | 61 passed |
| `cargo test -p inkvault-core --test nested_emphasis_tests` | 3 passed |
| `cargo test -p inkvault-core --test multiline_emphasis_tests` | 5 passed |
| `cargo test -p inkvault-core --locked -- --skip format8_provider --skip a_storage_read` | pass |
| `cargo test -p inkvault-app --bin inkvault image_preview::tests` | 6 passed |
| `cargo test -p inkvault-app --bin inkvault spelling::tests` | 4 passed |
| `python scripts/i18n_catalog.py --check` | 825 ids, pass |
| `INKVAULT_AUDIT_SERIAL=1 bash scripts/source-audit.sh` | pass — PASS=1025, FAIL=0 |

**Audit harness note.** The parallel (worker-stripe) mode misreports on this Windows host: the same
tree gave 202 failures in parallel and 0 in `INKVAULT_AUDIT_SERIAL=1`. The serial run is the one
recorded. Seven guards needed updating for this iteration's intended behaviour, none weakened:
manager opens a new window (item 8), `Indexed` is a `tr_args` id, the media scope reads the vault
override, the preview ceiling is the `max_edge` parameter, the closing delimiter is no longer
dereferenced, the row-rect guard now inspects `row_rects`, and the indentation guard tolerates
rustfmt's line wrapping. Three Python guards also gained `encoding="utf-8"` on file reads, which is
why they failed under Windows' cp1251 default rather than on the code.

### Packaging warnings, resolved

`just package-windows` reported two warnings. Both were fixed/explained rather than ignored:

- `TRAFFIC_LIGHT_DRAG_ID is never used` — the constant names the macOS/Linux drag strip; Windows
  names its own (`topbar-drag-left`) and every use of the constant was already inside a
  non-Windows `cfg`. The constant itself is now `#[cfg(not(target_os = "windows"))]`, so Windows no
  longer compiles an unused item and the macOS/Linux paths are byte-for-byte the same.
- `set_vault_git_auto_commit_interval` / `set_vault_git_auto_commit_media are never used` — both
  are called from the standalone Settings window and the in-window overlay. A fresh
  `cargo check --release -p inkvault-app` reproduces no warning, so the packaging log came from a
  tree built before those call sites landed; no code change was needed.

**Two core integration tests still fail in modules this iteration does not touch:**

- `cryptomator_provider::format8_provider_*` — `SyncIncomplete` from the vendored oxcrypt provider.
- `file_io::a_storage_read_reports_the_same_mtime_and_size_a_scan_does` — Windows mtime granularity.

Reported as failures, not as passes.

## Reader feedback after the commit (iteration 113 fixes)

- **Image ingest is a choice, not a silent rule.** The paste modal now carries `Save as: Auto /
  WebP / JPEG` (`image-paste-format-*`), with the 1536 px ceiling stated under it. `Auto` is the
  old behaviour (lossless WebP for alpha, JPEG otherwise, source bytes when it already fits);
  `WebP` and `JPEG` always convert, because choosing a container must not hand the source PNG back.
  JPEG composites transparency onto white instead of dropping it. The choice is session-level and
  also used by the network-image prompt, which gained a cycling `Save as: …` chip; the downloader
  converts on its worker before the filename extension is chosen. Base64 embeds keep their 960 px
  preview rule, unchanged.
- **The Git question is stacked.** `Initialize Git` and `Ignore` now sit in a column, both
  full-width, the primary answer first and the decline beneath it (`git-init-vault`,
  `git-init-vault-ignore`).
- Tests: `image_preview` 10 (four new: explicit WebP keeps alpha, explicit JPEG flattens to white,
  explicit format stays capped at 1536, Auto is byte-identical to the old media copy); i18n
  829 ids; fmt, clippy clean; audit PASS=1025 after the paste-preview guard was pointed at
  `reencoded_at_most` (the rule moved there when explicit formats were added).
- Pre-existing, not claimed: `inline_image::tests::encrypted_image_resolution_uses_logical_paths_and_rejects_native_paths`
  fails on Windows because the test directory name is invalid there (`os error 123`).
