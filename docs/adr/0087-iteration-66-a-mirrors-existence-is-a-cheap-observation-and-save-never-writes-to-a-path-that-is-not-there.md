# ADR-0087 — Iteration 66: a mirror's existence is a cheap observation, and Save never writes to a path that is not there

**Status:** accepted

**Supersedes:** three implicit rules, quoted.

1. The implicit rule that a mirror's external association is re-checked only when the workspace is
   **opened** — `refresh_missing_entries`, the content-reading pass that runs from `prepare_external_workspace`:

   > `refresh_missing_entries(&root, &mut session)`

   What stands: opening the workspace is where a mirror's news is *retracted*, because retracting it
   needs the content and opening is when the cost is affordable. What is superseded is that opening is
   the **only** time it happens. A source deleted while the window sat focused was therefore invisible
   until the reader left the vault and came back — the one change a watcher cannot report once its
   event has been missed.

2. The implicit rule that "Save" writes to the recorded path whenever a path is recorded:

   > `if entry.original_path.is_some() { self.begin_external_remove_export(prompt.relative_path, None); … }`

   What stands: a live source is written **in place**, and the write and the mirror removal are one
   transaction — a failed write never removes the mirror. What is superseded is that a *recorded* path
   is treated as a *writable* path. For a source that has been deleted, writing there recreates a file
   nobody asked for, at a path nobody chose.

3. The implicit rule that the close-mirror card sizes itself to its content, with the overlay supplying
   only a centring box:

   > `.w(rems(520.0 / 16.0)) .max_w(rems(520.0 / 16.0)) .p_5()`

   What stands: the card is centred in a dimmed overlay and carries its own padding. What is superseded
   is that nothing caps its **height**. In a short window the flex layout squeezed the card and the
   three-button row painted below its own background, over the page behind it.

## Context

All three are the managed Temporary-files workspace — the mode where InkVault keeps an identity-managed
mirror of a file that lives outside the vault (`is_temporary_workspace()` is `external_workspace.is_some()`).
The reader reported three symptoms in that mode:

> «не оперативно замечается что файл удален … только после заново захода в ваулт … когда выбрано
> сохранение удаленного файла — то нажав сохранить должно запускаться окно системное сохранить как …
> если во внешний файл не удалось сохранить или отмена на уровне системного диалога выбора пути и имени
> появилось то не удаляем зеркало — во всплывающем окошке выбора удаленный файл закрывать или отменять
> (3 кнопки внизу) эти 3 кнопки вылазят за пределы нижнего края этой модалки, чего не должно быть»

The three are one theme: the mirror's **external half** is not something InkVault controls, so every
assumption that it is still there has to be re-checked, and the one place that asks the reader about it
has to be able to draw its own question.

## Decision

**1. Existence is a cheap observation on a clock and on activation.**

`reobserve_external_existence(root, session)` in core answers only *does it still exist*, with a `stat`
per file and **no content read**. It is deliberately **add-only**: it can establish that a source is
gone, and it can never un-say it — retracting that news would mean knowing the new content, which is the
read the pass exists to avoid. The full `refresh_missing_entries` remains the only place news is
retracted, and it runs on workspace open.

`WorkspaceWindow::reobserve_external_existence_if_stale(floor)` runs it under two triggers, both gated on
`is_temporary_workspace()`:

* the event pump, at `EXTERNAL_EXISTENCE_POLL_INTERVAL` (5 s) — inside the reader's "understand within
  about five seconds" and two orders of magnitude cheaper than the content refresh it replaces;
* window activation, at `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` (1 s) — the reader's own gesture, answered
  at once, but with a floor so a focus flap cannot become a stat storm.

The check stamp is written **before** the pass, so re-entry is impossible by construction.

**2. Save writes in place only when the source is a live file.**

`external_entry_needs_save_as(entry)` re-checks the record rather than trusting it: `None => true`, and
`Some(path) => !path.is_file()`. In `confirm_external_close_save`, the in-place branch is now
`if !external_entry_needs_save_as(&entry)`, so a deleted source (or no source) falls through to the
existing `cx.prompt_for_new_path` Save As flow. That flow is already the honest transaction: the chosen
path is handed to `begin_external_remove_export`, and the export — the external write, then the mirror
removal — is what removes the mirror. A cancelled dialog takes the `_ =>` arm, which only clears
`waiting`; nothing has been written, so nothing is removed.

**3. The card is capped by its overlay, and its body gives way.**

The overlay owns the margin (`.p_6()`), so the card's `.max_h_full()` is a height that already leaves the
window edges clear. The card is `.overflow_hidden()` as a backstop; the title and the button row are
`.flex_none()`; and the description is wrapped in `#external-close-body` with `.flex_1()` +
`.min_h(rems(0.0 / 16.0))` + `.overflow_y_scroll()`. The body is the part that gives way, and the three
buttons are pinned inside the card's own background at any window height.

## Consequences

* A deletion now shows as the red mark within ~5 s, or within a second of the reader returning to the
  window, without a content read and without a filesystem watcher on the external originals (which
  InkVault has never had — it watches the vault, and a source deleted outside the vault is exactly the
  event that watcher cannot see).
* The pass can say "gone" and cannot say "back". A source that reappears stays `MissingOriginal` until
  the workspace is opened again. That is deliberate: the alternative is claiming "in step" about a file
  nobody has read, or inventing a conflict. `refresh_missing_entries` on open is where it corrects.
* A missing *mirror* is also established (`MissingCache`), because its existence is a stat too. The
  mirror-**filename** repair stays out of this pass: finding a moved mirror means walking the vault root
  every tick, and a moved mirror is a migration concern, not a per-tick one.
* Save on a deleted source now costs one system dialog. That is the only way to learn where the file
  should go, and cancelling costs nothing — no byte written, mirror intact.
* The card can no longer overflow at any window height; a very short window scrolls the description
  instead of pushing the buttons out.
* No dependency was added, removed or upgraded.

## Verification

* New guard `Iteration 66 a deleted external source is noticed by a stat-only pass on a clock and on
  activation`: the pass body carrying no `read_external_text` and no `fingerprint_if_regular_file`, its
  `is_file()` stat, the three mutations it may make, the add-only `&& !entry.original_missing` guard, the
  absence of `find_mirror_by_file_name`, both interval constants, the `is_temporary_workspace()` gate,
  the floor comparison, the pre-pass stamp, and both call sites (the pump at `POLL_INTERVAL`, activation
  at `ACTIVATION_FLOOR`).
* New guard `Iteration 66 Save on a deleted source asks the system for a path and keeps the mirror if
  cancelled`: `external_entry_needs_save_as`'s two arms, the `if !external_entry_needs_save_as(&entry)`
  branch in `confirm_external_close_save`, the in-place export, the `prompt_for_new_path` fall-through,
  the cancel arm clearing only `waiting`, and the chosen path reaching the same export transaction.
* New guard `Iteration 66 the close-mirror modal caps its height so its three buttons cannot escape`:
  the overlay's `.p_6()`, the card's `.max_h_full()` and `.overflow_hidden()`, the `#external-close-body`
  scroll container, the `>= 2` pinned `.flex_none()` children, and all three decision buttons still
  present.
* Unit tests in `crates/core/src/external_workspace.rs`:
  `reobserve_reports_a_deleted_original_without_reading_any_content` (a deleted source becomes
  `MissingOriginal`, the stale observation is cleared, and the pass is idempotent),
  `reobserve_is_add_only_and_never_retracts_that_a_source_is_gone` (the source returns and the status
  does not), and `reobserve_leaves_a_synced_entry_alone_and_reports_a_missing_mirror` (a clean tree
  reports no change; a deleted mirror becomes `MissingCache`).
* Every guard above is proven non-vacuous by the mutation probe, including the multi-line anchor that
  removes `.overflow_y_scroll()` from the body chain and the one that drops the header's `.flex_none()`.
