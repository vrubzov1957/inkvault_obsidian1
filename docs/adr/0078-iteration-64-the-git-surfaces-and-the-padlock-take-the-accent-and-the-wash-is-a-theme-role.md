# ADR-0078 — Iteration 64: the Git surfaces and the padlock take the accent, and the read-only wash becomes a theme role

**Status:** accepted

**Supersedes:** two rules, each quoted below. Everything else in the records they come from stands.

ADR-0065 §5 decided, of the read-only top-bar wash:

> "It is deliberately **not** a theme role: the point of the tint is that it is the *same* unmistakable
> signal in every theme, so it must not be a surface a theme can repaint."

That is replaced: the tint **is** a theme role now, with the old violet as its built-in default. ADR-0065 §5's
other clauses — the three grounds painted through one helper, `Rgba::blend`, the gate on
`AppSettings::read_only_mode` rather than on reading mode, and "paint-only, nothing about the layout or the
state moves" — all stand.

ADR-0077 decided, of the hue the lock and the wash shared:

> "The hue is still one literal, shared by two carriers that now say two different things."

That is replaced: there is no shared literal. The padlock is drawn in the theme's **accent**, and the wash is
a theme role of its own. ADR-0077's actual subject — that a locked tab and read-only mode are independent
states, that the tab's ground says nothing about read-only, and that the padlock is what carries the lock —
is untouched, and this record keeps it.

## Context

Three reports from the reader, on the ADR-0077 build:

> "область всплывающая гит-истории ниже иконки гит … также можно сделать ее не всегда синюю а цветом акцента
> основным темы"

> "у нас есть замочки-иконки справа табов когда зафиксированы. Сделать чтобы были они не просто сиреневым а
> цветом акцента (например внизу иконки активные чем подсвечиваются уже)"

> "у нас есть цвет заблокированой шапки при read-only режиме. сейчас сиреневый. нужно расширить тему
> цветовую (и темные и светлые предустановленные) чтобы задавать можно было цвет шапки этой. сиреневый для
> inkvault темы, у aurora будет уже иной, синеватый гармоничный"

The first two are the same mistake in two places: a role borrowed for something it does not mean. `LINK` is
the *hyperlink* role — "this text is a link you can open". A changed file, an open history toggle, a restore
button and a "Commit now" button are none of those. A locked tab's padlock is not a hyperlink either, and the
violet it wore was a literal that could not follow a theme.

The third is the opposite: a signal that was deliberately theme-proof turned out to be a signal the reader
wants to belong to the theme. That is not a contradiction of ADR-0065's reasoning — it was right while there
was one theme family — it is the same reasoning applied to a shell that now has two.

## Decision

### 1. The Git family speaks the accent

`render_git_navigation_controls`, `render_git_history_popup` and the Git sidebar's callout button paint with
`ACCENT` instead of `LINK`: the changed-file glyph, the open-toggle's border, the per-row restore glyph, the
"Commit now" button and the "Initialize Git" button. `ACCENT` is the role the rest of the shell already uses
for "this is the live/primary one of these" — the bottom bar's active toggles, the editor focus control, the
filter field's selection — which is exactly the statement a Git control makes.

The `preview` state keeps `WARNING`. "You are looking at the past" is a different statement from "this file is
changed", and folding it into the accent would make one colour say two things — the mistake ADR-0077 was
written to undo.

### 2. The padlock is the accent

`shell::locked_icon_color()` resolves `ACCENT` at render time instead of returning a fixed violet. A locked
tab is the same kind of statement the bottom bar's active toggles make, and the reader named that precedent
by name. The padlock is still a glyph over a surface and still takes its colour at full strength; what changed
is only *which* colour, and that it is no longer a literal.

### 3. The read-only wash is a theme role

`ThemeColorRole::ReadOnlyTopbarTint` joins the semantic roles, with the refinement key
`read_only.topbar_tint` and a value that carries its own alpha (it is composited with `Rgba::blend`, not
painted as a surface). Its **built-in default is the old violet** — `DEFAULT_READ_ONLY_TOPBAR_TINT`,
`#8250DF` at 16 % — so every theme that does not name it, bundled or user-written, resolves to exactly the
colour it has today. That is ADR-0009's compatibility rule for a new token, applied rather than restated.

`shell::topbar_surface(token, read_only)` is unchanged in shape: it blends the role instead of the literal,
so the bar's three grounds still cannot drift apart.

The bundled Aurora themes name a blue — `#65B8FF` at 16 % for Aurora Night, `#1769AA` at 16 % for Aurora Day
— which is what the reader asked for ("синеватый гармоничный"). The InkVault themes deliberately do **not**
name it: falling back to the built-in default is what keeps "Portable Classic Dark resolves to the same
runtime palette as the hard fallback" true (ADR-0009, Validation).

`LOCKED_VIOLET` is deleted. It existed only to be shared, and nothing shares it any more.

## Consequences

* Every Git control, and the padlock on a locked tab, follow the theme's accent in every theme.
* A theme can name the read-only cast; a theme that does not is byte-identical to before.
* The lock and the read-only wash are now carried by two different roles, which is *more* faithful to
  ADR-0077's point than the shared literal was: they were always independent facts.
* One new semantic role and one new JSON key exist. A user theme that names `read_only.topbar_tint` and is
  loaded by a build without this iteration reports it as an unknown token and ignores it — the pre-existing
  forward-compatibility path, unchanged.
* The tab strip still says nothing about read-only, and the padlock is still the only thing that carries the
  lock.

## Verification

* `scripts/source-audit.sh`: the two ADR-0077 assertions inside
  `Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the violet padlock` are
  **re-pinned** — the guard's name changes with them — because this iteration replaces the rule they pin.
  A new `Iteration 64 the Git surfaces and the padlock take the accent and the wash is a theme role` guard
  pins the four substitutions, the role, its default, the refinement key, the Aurora override and the
  deletion of the literal.
* `cargo test --workspace`: the theme test that walks every role asserts the new one resolves to a non-zero
  alpha in both built-in palettes.
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`). `cargo deny` is not
  installed and was **not run**.
