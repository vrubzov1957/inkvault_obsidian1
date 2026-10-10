# ADR-0077 — Iteration 63 fourth correction: a locked tab and read-only mode are different states

**Status:** accepted

**Supersedes:** the tab-tint rule shipped in iteration 63, quoted below from
`docs/iteration_reports/inkvault-iteration-63-report.md`, feature (c). Everything else in that feature —
the tab's double-click gesture, the one shared `toggle_tab_lock`, and the header's own read-only wash —
stands. ADR-0065 §5 (read-only tints the top bar) is untouched and still correct: the header keeps
carrying reading mode, on its own surface.

> "`topbar_surface(token, read_only)` is the function the topbar itself calls
> (`bar_surface(BG_TAB_BAR, read_only)`), so the two purples **cannot drift into two purples** — there is
> one tint, blended over whichever surface the theme gives. The condition is `read_only && locked`, not
> `locked`: with read-only mode off the tint is a no-op, so the purple always means "locked **and**
> read-only", never one of the two on its own."

The one-tint rule survives; what it applies to does not. A locked tab no longer takes the wash at all, and
neither state is gated on the other. The hue is still one literal, shared by two carriers that now say two
different things.

## Context

The reader, on the ADR-0076 build:

> "у табов сейчас фон-редим цветной ставится фиолетовый лишь когда стоит режим read only — не верно,
> должны быть независимы эти стейты — заморозка таба и заморока рид онли это разное"
>
> "уберем управление цветм фона у табов, вместо этого делаем такой пурпурным именно замочек иконку в
> табе, какой появляется когда таб заблокирован"

So: **freezing a tab** and **switching the vault to read-only** are facts about different things. A tab can
be frozen while the vault is writable, and the vault can be read-only with nothing locked. Compositing them
into one condition (`read_only && locked`) produced the worst of both: the purple meant two things at once,
and a locked tab looked completely ordinary whenever read-only was off — which is most of the time, so the
signal was usually invisible exactly when it mattered.

There is a second, smaller reason the wash was the wrong carrier. A wash works on a **surface**: it is
composited over a ground that stays visible underneath, which is why 16 % over the bar reads as a cast. A
padlock is a 12 px **glyph** with nothing beneath it, so the same 16 % over the tab's own background is a
muddy grey with a hint of purple. The lock had to be carried by something that takes the hue at full
strength.

## Decision

1. **A tab's ground is the theme's own surface and nothing else.**
   `.bg(if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE })`. No `topbar_surface`, no wash, and no
   `read_only` anywhere in `render_tabbar` — the gate is gone, not merely widened.
2. **The padlock carries the lock.** The icon a locked tab already shows is drawn as
   `icons::icon(icons::LOCK, 12.0, crate::ui::shell::locked_icon_color())` — `Hsla::from(LOCKED_VIOLET)`,
   the hue at full strength, in place of the previous `ICON_MUTED`. It appears when and only when the tab
   is locked, and it is unaffected by read-only mode.
3. **One hue literal, two carriers.** `LOCKED_VIOLET` is `#8250DF`; the wash is
   `Rgba { a: 0.16, ..LOCKED_VIOLET }` and the padlock is `Hsla::from(LOCKED_VIOLET)`. The two cannot
   drift into two purples, which was the point of the original helper, and the derivation now runs one way
   instead of being duplicated.
4. **The header still carries reading mode alone.** `render_topbar` is unchanged: the bar's three grounds
   take `topbar_surface(.., read_only)`. Reading mode is the bar's statement; the lock is the tab's.

### Why not just drop `read_only &&` and tint on `locked`?

That would make a locked tab purple, which is the signal the reader wants — but it would paint it with the
**read-only** colour, so the tab would say "the vault is read-only" while meaning "this tab is frozen".
Same hue, wrong sentence, and the two would be indistinguishable again the moment a theme changes the tab's
ground. The independence the reader asked for is about the *states*, so it has to be about the *signals*
too: each state gets its own carrier.

## Consequences

* A locked tab is visible whether or not read-only mode is on, and the padlock is the only thing that
  changes — the tab's ground, its border and its text colour are untouched.
* Read-only mode is still announced by the header's wash and by the breadcrumb's glyph, and now by nothing
  in the tab strip, so it is announced in exactly one place.
* A locked tab can no longer be mistaken for "the vault is read-only", and read-only mode can no longer be
  mistaken for "this tab is pinned".
* No layout, state or hit-testing moved: `icons::icon` takes a colour, so this is a paint-only change, the
  same promise ADR-0057 makes about the toggle.
* The hue is one literal, so a future change to the violet still moves both carriers together.

## Verification

* `scripts/source-audit.sh` guard **`Iteration 63 the breadcrumb toggles reading mode and a locked tab
  wears the violet padlock`** (`PY63D`, re-pinned and renamed — its old name asserted the coupling this
  ADR removes): the tab's ground is `bg(if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE })`;
  `topbar_surface` must **not** appear in `render_tabbar`; `read_only` must **not** appear anywhere in
  `render_tabbar`; the padlock must be `icons::icon( icons::LOCK, 12.0,
  crate::ui::shell::locked_icon_color(), )` and must **not** be `ICON_MUTED`; the wash must be
  `Rgba { a: 0.16, ..LOCKED_VIOLET }`; `locked_icon_color` must be `Hsla::from(LOCKED_VIOLET)` and not
  derive from the wash; and the header must still call `bar_surface(BG_TAB_BAR, read_only)`.
* Five new probe cases over that guard (64 in total for the iteration): restoring the wash, re-gating a tab
  on `read_only`, demoting the padlock to `ICON_MUTED`, de-duplicating the hue literal, and drawing the
  padlock from the wash.
* **The runtime proof is the reader's eye.** Lock a tab with read-only mode off and the padlock is violet
  while the tab's ground is unchanged; turn read-only on and only the header tints.

## Related

* `docs/adr/0065-…` §5 — read-only tints the top bar, through `shell::topbar_surface`.
* `docs/adr/0075-…` — the record whose guard name this renames.
* `docs/adr/0076-…` — the third correction, which this follows.
* `docs/iteration_reports/inkvault-iteration-63-report.md` — feature (c), rewritten.
