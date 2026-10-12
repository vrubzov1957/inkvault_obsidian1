# ADR-0081 — Iteration 64 fourth: a tab carries a persisted colour label

**Status:** accepted

**Supersedes:** one rule, quoted below. Everything else in the record it comes from stands.

ADR-0077 §1 decided, of a tab's ground:

> "**A tab's ground is the theme's own surface and nothing else.** `.bg(if active { BG_TAB_ACTIVE } else
> { BG_TAB_INACTIVE })`. No `topbar_surface`, no wash, and no `read_only` anywhere in `render_tabbar` — the
> gate is gone, not merely widened."

That is replaced: a tab's ground may now carry the tab's own **colour label** as a tint. ADR-0077's actual
subject is untouched and still enforced — the strip mentions `read_only` nowhere, the ground says nothing
about read-only, and the padlock remains the only carrier of the lock. "Nothing else" meant "not read-only,
and not the top bar's wash"; it now means "the theme's surface, plus a label the reader put on *this tab*".

## Context

The reader, on the ADR-0077 build:

> "нужно чтобы можно было сделать цвет настраиваемый у табов (само собой сохраняемый после перезапуска).
> Можно взять как при нажатии правой кнопкой мышки на файл в списке файлов — там есть строка с фиксированными
> лейблами — у нас в табах по аналогии нужно (только цвета когда в фоне таба чуть нежнее, не такие яркие — за
> счет прозрачности или еще чего-то сделать, или само сделается — но критично важно чтобы не потерять в
> производительности рендера, так как критично для нас это)"

The file list already has the whole mechanism: a fixed swatch row (`TREE_LABEL_OPTIONS`), one
`TreeLabelColor` enum, and a label stored in `VaultDecorations` keyed by relative path. A tab needs the same
**choice** but a different **home**. A tab is not a path — it has no file at all until the reader navigates
in it — and its label has to travel with it through close, reopen and reorder, and survive a restart. That is
exactly what `SessionTab.locked` already does, so the label follows the lock's precedent rather than the
file label's.

## Decision

### 1. The label lives on the tab, and is persisted with the tab

* `NavigationTab` gains `color: Option<TreeLabelColor>`; `VaultModel` gains `tab_color(tab_id)` and
  `set_tab_color(tab_id, color) -> bool`, which returns whether anything changed so a click on the swatch a
  tab already wears does not dirty the session.
* `SessionTab` gains `#[serde(default)] color: Option<TreeLabelColor>`, so a session written before tab
  colours existed deserialises **in place** with every tab uncoloured — the state such a session was actually
  left in. `restore_tabs` and `sync_session_navigation` carry it both ways, and the legacy `open_tabs` path
  (which predates both locking and colours) restores `None`.
* `WorkspaceWindow::set_tab_color` marks the session dirty and reports the choice in a notice, because the
  swatch row gives no other confirmation that the click landed.

The enum is shared with the file labels on purpose: it is the same *choice* — a fixed swatch picked from a
fixed row — so the two must not be able to disagree about what "purple" is.

### 2. The tab's context menu grows the same Label row the file menu has

A "Label" caption, a cross that clears it (outlined with the accent while nothing is set, mirroring the file
menu exactly), and the seven swatches. Same ids-per-target shape, same selected outline. The row is placed
first, and the menu's estimated height grows by it, so the popup still clamps inside the viewport.

### 3. The ground is a wash, and only a wash

`tab_ground(active, color)` returns the theme's own active or inactive tab surface, **unchanged**, when the
tab has no label; with a label it composites the label colour over that surface at a low alpha — 20 % on an
inactive tab, 30 % on the active one, which is the same relationship the two surfaces already have between
themselves.

The reader asked for a tint rather than a painted block, and a tint is also what keeps the cost honest: one
`Rgba::blend` per tab per frame over a handful of tabs. Nothing is cached, nothing is measured, no new
allocation is made, and nothing on the editor's row-shaping path is touched — the performance the report
flagged as critical is the editor's, and it does not see this. An unlabelled strip is byte-identical to what
it was before labels existed.

## Consequences

* A tab can be coloured from its own context menu, in the same way and from the same swatches a file can.
* The colour survives a restart, a reorder, and a close-and-reopen of the tab, because it is stored on the
  tab and written by the session that already stores the tab order and the lock.
* A session written by an older build loads unchanged; a session written by this build and read by an older
  one loses only the colours (the field is unknown to it), which is the pre-existing forward-compatibility
  path.
* The tab strip still says nothing about read-only, and the padlock still says nothing about colour.
* No new dependency, no new setting, no change to the tab's text colour, border or hit testing.

## Verification

* `scripts/source-audit.sh`: a new
  `Iteration 64 a tab carries a persisted colour label and its ground is a wash of it` guard pins the model
  field and its two accessors, the session field and its `#[serde(default)]`, both directions of the round
  trip, the label row in the tab menu, the ground helper, the two alphas and the unlabelled early return.
  The ADR-0077 guard's "a tab ground is the theme's own active or inactive surface and nothing else"
  assertion is **re-pinned** to the new ground expression.
* Unit tests: `VaultModel::set_tab_color` reports a change once and not twice; `restore_tabs` carries a
  colour through a session; `tab_ground` returns the theme surface unchanged for `None` and a blend for
  `Some`.
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`). `cargo deny` is not
  installed and was **not run**.
