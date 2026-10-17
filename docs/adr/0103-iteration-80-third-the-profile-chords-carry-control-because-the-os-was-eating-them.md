# ADR-0103 — Iteration 80 third: the profile chords carry Control, because the OS was eating them

**Status:** accepted

**Supersedes:** ADR-0102 D1, the chord spelling, in one sentence only — quoted here so the replaced
rule cannot be misread: *"**D1 — the chords are the profile initials: `Cmd/Ctrl+Alt+S`, `C`, `N`.**
The first candidate was the digits, `Cmd+Alt+1/2/3`, matching the menu order — but that family is
taken: it is the three headings."* The initials stand; what changes is the modifier set. D2 (thin
handlers), D3 (the menu names its chord) and everything ADR-0102 says about the digit family being
taken all stand.

---

## Context

The reader measured it directly: `Cmd+Alt+N` never reached the app — the OS consumed the chord and
did something of its own. A binding the system eats is worse than no binding: the menu row named a
shortcut that did not work, and the two-key letters that felt free on paper were not free in the
hand. (The digits had already been ruled out on the same grounds — `Cmd+Alt+1/2/3` are the
headings, and `Cmd+Shift+3` is a macOS screenshot chord.)

## Decision

**The profile chords carry all three modifiers: `Cmd+Ctrl+Alt+<letter>`.** On Windows/Linux the
same physical chord reads `Ctrl+Alt+Win+<letter>`, because GPUI's `cmd` modifier *is* the platform
key — Command on macOS, the Windows key on Windows, Super on Linux. Three consequences are stated
rather than left implied:

* **One binding per profile, not two.** The `cmd-…`/`ctrl-…` pair every other chord in the keymap
  carries exists because macOS uses Command and the other platforms use Control, so each platform
  needs its own spelling. A chord that *requires both* platform and control needs no pair: the
  two-binding pattern here would be two ways to name a chord neither platform matches alone.
* **Four keys is what makes the chord safe.** No OS facility and no common application claims
  `Cmd+Ctrl+Alt+<letter>` on any platform; a three-modifier chord is heavier to press precisely
  because it is harder to collide with. The keymap test pins the modifier set — platform *and*
  control *and* alt, no shift — so a later "simplification" back to two modifiers fails a test
  before it fails a reader.
* **The two-modifier spellings are retired, not left as dead entries.** The audit guard asserts the
  consumed `Cmd/Ctrl+Alt+S/C/N` forms are absent from the keymap, because a binding that cannot
  reach the window is a menu hint that lies.

The menu hints follow the chord: `⌃⌥⌘S` / `⌃⌥⌘C` / `⌃⌥⌘N` on macOS (control, option, command —
the platform's own glyph order), `Ctrl+Alt+Win+S` / `C` / `N` elsewhere.

## Consequences

* The chord is heavier to press. That is the trade the reader asked for: a shortcut that always
  works beats a shortcut that works until the OS wants the same keys.
* `ShellProfile::ALL` order, the thin handlers, the menu hints' placement and everything else from
  ADR-0102 is unchanged.
