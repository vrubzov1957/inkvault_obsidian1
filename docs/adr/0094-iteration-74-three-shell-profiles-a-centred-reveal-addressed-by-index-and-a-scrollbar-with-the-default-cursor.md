# ADR-0094 — Iteration 74: three built-in shell profiles, a centred reveal that addresses its landing by index, and a scrollbar that stops claiming to be editable text

**Status:** accepted

**Supersedes:** two rules from ADR-0055 (iteration 55). The replaced rules, quoted:

> *"14. **A found hit is centred, and the viewport moves only when the hit is off screen.** … and lands
> centred by scrolling the line to the top and then pulling up by **half the measured viewport**
> (`scroll_by(px(-half_viewport))`, which the list clamps at the document start, so a hit near the top
> of a note stays on screen)."*

> *"19. **The centred hit is centred on its row, not on its block.** … `centre_editor_list_on_top`
> scrolls by `half_viewport - row_offset` of the **measured** `viewport_bounds().size.height`"*

Everything else in ADR-0055 stands: the on-screen test, the one-shot `pending_centred_scroll_offset`
carrier, the row-not-block centring, and the tween that carries `centre_offset`. What is replaced is
only **how the pull-up reaches the list**: not `scroll_by`, but an index-addressed `scroll_to`.

No other ADR is superseded. ADR-0014 (per-vault presentation), ADR-0015 (instance lock and vault
switch), ADR-0054/0056 (bottom bar), ADR-0074/0076 (the height a block is as tall as) and ADR-0088
(two-line flat list) all stand and are built upon.

---

## Context

Three field reports and one feature request arrived together.

**1 — profiles.** The reader asked for a way to switch the whole interface between a Sublime-like
minimal editing shell and a Simplenote-like note-list shell "quickly", and supplied a normative
implementation handbook (`inkvault-ui-shell-profiles-implementation-handbook-v1.md`) plus a
motivation supplement. The handbook fixes the model (a non-destructive per-vault overlay), the
ownership of every piece of state, the three built-in profiles and their matrix, and the order the
work has to be done in.

**2 — the find bar moved the note but showed nothing.** Stepping to the next hit scrolled the editor
and left the hit off screen. The cause is a property of the list, not of the find bar.
`ListState::scroll_by` resolves its distance through the list's **measured-height summary**: it adds
the distance to `cursor.start().height` at the current item and then seeks the item that contains the
result. The editor list is virtual and measures only what it paints, and `ListItem::Unmeasured`
contributes zero height, so the summary is a **lower bound** on the document. A pull-up of half a
viewport, resolved against a summary in which every block between the document start and a far hit
counts as zero, seeks an item too early and lands the viewport **above** the hit. The page-turn path
had already refused `scroll_by` for exactly this reason (ADR-0056: *"the page step must never go back
to `scroll_by`"*), and the centred reveal was the last caller still using it.

**3 — the editor's scrollbar showed the text caret.** The bar is painted *inside* the editor body,
which sets `CursorStyle::IBeam` on itself, and gpui resolves a hovered cursor by folding
`next_frame.cursor_styles` in **reverse paint order** and taking the first request whose hitbox is
hovered. A bar that names no cursor of its own therefore inherits the body's I-beam. The old comment
said this was deliberate — *"No cursor is set anywhere on the bar"* — but the intent behind it was
only that the bar must not show the up/down *resize* glyph. It accidentally left the bar claiming to
be editable text.

## Decisions

### The profile model

**D1 — a profile is a non-destructive overlay, and the effective shell is derived, never stored.**
`inkvault_core::shell::resolve(input) -> EffectiveShell` is a pure function of ordinary preferences,
the vault's soft overrides, the session, the runtime panel, the workspace kind and the focus layer.
It is recomputed at the top of every frame and before any shell mutation. Nothing writes it back into
a preference: a profile that copied its answer into `sidebar_visible` would survive its own exit.

**D2 — the persisted identity is a raw string, not an enum.** `VaultPresentationSettings.shell_profile`
is `Option<String>` and is parsed at read time into `PersistedShellProfile::{Missing, Known, Unknown}`.
An enum-valued field would serialise an id this build does not know as `null` or as `standard`, and
opening a vault writes metadata (`last_opened_with`, normalisation) — so a build that met a newer
build's profile id would destroy the reader's choice on the **first open**. An unknown id runs as
`Standard`, raises one notice per open, and is replaced only by an explicit selection. A non-string
field is a metadata load error rather than a silent reinterpretation.

**D3 — three row kinds, and the kind is a table, not a branch.** `key_policy(profile, key)` is an
exhaustive match over both axes, so a new profile or a new row cannot be added without a decision.
`Locked` means the profile owns the value and a write is refused with a typed `LockedBy`; `Soft` means
the profile supplies a default that an explicit per-vault override beats; `Free` means the ordinary
preference decides. The two spelling rows are the only soft ones; their override lives in the vault
(`shell_soft_overrides`) and is shared by both profiles, because one user-level decision is easier to
explain than two that can disagree.

**D4 — one setter and one panel choke point.** `set_shell_pref(key, value)` is the only writer of a
shell row and `allow_temporary_surface(surface)` is the only question an opener of Git / vault search
/ Read Aloud asks first. A hard-locked row is refused **before** any state moves, so "no locked action
mutates state through UI, Settings, command or worker path" is a property of one function rather than
of every call site.

**D5 — the file surface lock pins the file list, not the panel.** `FileSurfacePolicy { locked,
default }` names the list, and `allowed_temporary_surfaces` names the panels a profile permits.
`Code` pins `FlatFiles` and allows Git as a temporary surface that returns to Flat when it closes;
`Notes` allows none. `EffectiveShell::resolved_surface(runtime)` is the single answer to "what does
the sidebar paint", so "Flat is locked" and "Git is reachable" are not a contradiction.

**D6 — the Settings surface renders the composed shell, and a locked row is not a control.** The
Interface rows show the *effective* value (the value the reader actually sees) and a locked row
carries **no click handler at all** rather than a disabled one: a disabled handler still exists, and
the contract is that no path writes the row. The escape sentence — *"Fixed by Notes. Choose Standard
to change it."* — is printed under it, because a lock with no way out reads as a bug.

**D7 — the focus overlay composes above the profile and writes nothing.** Focus mode clears the
sidebar, tab strip, status bar and right pane *after* the profile has been composed, so a profile that
forces the sidebar visible and a focus mode that hides it are not in conflict; exiting focus gives the
profile back. This is the same layering ADR-0014's `editor_focus_path` already had.

**D8 — follow is composed on in `Notes`, and the manual-scroll suspension is runtime state.**
Writing the session preference off — which is what Standard does and keeps doing — would be overridden
by the resolver on the very next frame, so the reader's hand would lose the scroll to the mode they
had just taken it from. `follow_suspended_until_active_file` is therefore a window field, set by a
manual scroll and cleared by the next active-file change; the session write is kept alongside it so
the profiles that read the preference behave exactly as before.

### The centred reveal

**D9 — the pull-up is addressed by index, through the editor's stable source-line unit space.**
`editor_offset_for_units(map, target_units, item_count, block_line_height)` resolves a source-line
position to `(item, pixels into item)` in the two steps the scrollbar's own `progress -> offset`
direction already took — `block_index_for_source_line` and `stable_offset_within_block` — and
`editor_scrollbar_target_offset` now calls the same helper, so there is **one** source→offset mapping
in the app instead of two that can drift. `centre_editor_list_on_top` converts the pull-up from pixels
to source lines with the hit block's own line metric (ADR-0074/0076) and calls it.

The landing is exact for the block it names, because `scroll_to` places the item at the scroll top
minus `offset_in_item` whatever the summary says. The **choice of block** is approximate when the
blocks between the viewport and the hit have never been painted — the metric is then the settings
estimate — which bounds the error to a few lines rather than to an unbounded shortfall, and keeps the
hit well inside the viewport. That is the honest limit of the list's public API: pixel-exact centring
across unpainted content is not derivable from it.

**D10 — a tween the bar started does not outlive the bar's claim.** `clear_find_results` cancels a
running editor scroll tween when it actually clears something, so a tween started for a hit cannot
keep moving the note after the counter stops naming one. The guard is on a real change, so the
ordinary empty-query pump never touches a page turn.

### The scrollbar cursor

**D11 — a scrollbar names the default cursor.** `.cursor(CursorStyle::Arrow)` on the thumb and the
track of every scrollbar (editor, tree, right pane, Git history, Git changes). `Arrow` is the default
cursor, not a resize affordance, so the original intent — the bar is not a splitter — is preserved
while the bar stops inheriting the editor body's I-beam.

## Consequences

- The shell composition is one `Copy` struct recomputed per frame; every renderer reads it and none
  re-derives it. The matrix is table-tested in `crates/core/src/shell/tests.rs`, including an
  exhaustive 17×3 policy table and the serde behaviour of the raw id.
- `VaultPresentationSettings` gains two additive fields and the schema stays 3.
- The Settings window now reads the target workspace's composed shell, which is what makes a locked
  row show the value the reader sees rather than the value they cannot change.
- Two `resolve` inputs are read from the workspace rather than from a preference:
  `AppModel::sidebar_visible` (the runtime mirror the toggle writes) and the runtime panel.

## Not decided here / still open

- **The `SettingsWriter` actor** (handbook §4.3) is not implemented. The profile contract does not
  depend on it: the feature's own persistence is vault metadata, which already goes through the
  existing atomic writer, and the app-settings path is unchanged. The actor's value is ordering and
  debouncing for concurrent app-settings patches, which is a hardening of a pre-existing path rather
  than a rule this feature needs. It remains open, and the handbook's own risk table lists it as
  "schedule a persistence spike".
- **Stale settings target** (handbook §6.4) is not implemented as a generation counter. The in-window
  vault switch replaces the GPUI root and therefore the workspace entity, so a Settings window bound
  to the old vault cannot reach a live workspace at all (`WindowHandle::update` fails); a counter
  would be dead weight on top of that. The broader "a full `AppSettings` snapshot can lose unrelated
  changes" risk is unchanged and remains documented.
- **Pixel-exact centring** across never-painted content, as explained in D9.
