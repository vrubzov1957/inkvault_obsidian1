# ADR-0186: Iteration 96 — a created item's name arrives from the caller, because the core holds no interface text

- Status: Accepted
- Date: 2026-10-25
- Amends: [ADR-0010](0010-managed-external-file-workspace.md) (the unsourced mirror's display name)

## Context

Creating a note in a Russian interface produced `Untitled.md`, and renaming that same note offered
`Без названия` as the default stem. Two spellings of one idea in one product, one of them English.

The cause is a placement, not a missed call. `crates/core/src/vault/operations.rs` created both new
items from a hardcoded stem:

```rust
pub fn create_note(root: &VaultRoot, parent: Option<&VaultRelativePath>) -> CoreResult<PathBuf> {
    create_unique(&dir, "Untitled", ".md", false)
}
```

The app's rename suggestion, in the same feature, already went through the layer
(`tr("Untitled")`). So the localization work of iteration 94/95 had reached every *label* and had
not reached the one string that becomes a **file name**, because that string is produced in a crate
that has no interface.

The core does own `Language` — the preference is persisted in `AppSettings`, so the enum lives there
— but it owns no catalog and no `tr`. That split is deliberate and documented in `i18n/mod.rs`: the
core decides *which* language, the app decides *what it says*. A `tr` in the core would either
duplicate the catalog or move the interface into the crate that parses files.

## Decision

**The stem of a created item is a parameter, and the app passes the translated word.**

- `create_note(root, parent, stem)` and `create_folder(root, parent, stem)` take the base name from
  their caller and validate it with the same `validate_rename_stem` the rename path uses: a caller
  that hands over `""` or `a/b` gets an error rather than a file named `.md` or a path outside the
  folder the reader chose.
- `create_unsourced_mirror_entry(.., display_name)` and `create_unsourced_mirror(.., display_name)`
  do the same for the managed mirror, whose `display_name` is what the sidebar and the tab show.
  `UNTITLED_DISPLAY_NAME` stays, and now means only what its new comment says: the fallback for a
  path with no usable stem, which is a derived name rather than a created one.
- The app resolves both words on the UI thread, *before* the create worker is spawned, and moves them
  into the closure. The worker must not read the language itself: a reader who switches language
  while a create is in flight would otherwise get a file whose name disagrees with the frame that
  asked for it.
- The collision rule is untouched. `create_unique` still tries `base`, `base 2` … `base 10000` with an
  atomic `create_new`, so a localized base numbers exactly as an English one did. That is the half the
  reader asked to have *verified* rather than changed, and it is now pinned by
  `create_note_numbers_a_localized_base_and_refuses_a_path_shaped_one`.

Rejected alternatives:

- **A defaulted parameter** (`stem: Option<&str>` falling back to `"Untitled"`). The default is the
  defect: it is how the English name got in, and it would let the next call site inherit it silently.
- **A `Language` argument to the core.** The core would then need the catalog, which is the split this
  design exists to keep.
- **Naming the file from the rename suggestion at commit time** (create `Untitled.md`, then rename it
  to the localized stem). Two filesystem operations, two reconcile deltas and a window in which a file
  with the wrong name is on disk and indexed.

## Consequences

- A Russian interface now creates `Без названия.md` and `Новая папка`, and the second note in a folder
  is `Без названия 2.md`. The name is a name: like any other file name it does not follow a later
  language switch, which is what the rename field is for.
- The created name is a translation, so a catalog entry is now a **filename** for two ids. A
  translation containing `/`, `\` or nothing fails the create with a visible error instead of writing a
  path, which is the loud failure rather than the silent one.
- `create_note` and `create_folder` have one more argument, and the three core tests that call them
  pass `"Untitled"` / `"New Folder"` explicitly — which is the point: the test now says what name it
  expects instead of inheriting one.
- The external mirror's `display_name` is persisted in `external-session.json`, so a mirror created in
  Russian keeps that name after a switch to English. It is replaced by the note's first line as soon as
  the reader writes one, and it is the same freezing a file name already has.
