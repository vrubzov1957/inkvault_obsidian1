# ADR-0102 — Iteration 80 second: the profile chords are the initials, and the menu names them

**Status:** accepted

**Supersedes:** nothing. ADR-0094 created the three shell profiles and put their switch in Settings
and in the document menu; this record adds the keyboard route and the menu hints that name it. The
policy rules — a temporary workspace takes no profile, the profile already in force is a no-op
rather than a rewrite, a failed persist stays in memory with a notice — are untouched, and the
chords deliberately go through the same `select_profile` the menu rows dispatch, so a key and a
click cannot disagree about what a profile change means.

---

## Context

Switching profiles needed the pointer. The document menu (the `⋯` in the top command bar) carries
the three rows, and Settings carries them too, but a reader who flips between Code for reading
source and Standard for prose had no keyboard route — and the menu that lists the profiles never
said that one existed.

## Decision

**D1 — the chords are the profile initials: `Cmd/Ctrl+Alt+S`, `C`, `N`.** The first candidate was
the digits, `Cmd+Alt+1/2/3`, matching the menu order — but that family is taken: it is the three
headings. `Cmd+Shift+1/2/3` collides with the macOS screenshot chords on `3`, and a family that
dies at `2` is worse than no family. The letters are three keys, they *name* the profile they
switch to, each sits in the `Cmd+Alt+` family that already holds the app-level commands (the
headings, the separator, the Read Aloud transport), none of `S`, `C`, `N` is bound there, and none
is a system-wide chord on any of the three platforms. One action per profile rather than one action
with a payload: a unit action is what `KeyBinding::new` binds and what the menu row dispatches, and
the profile order in `ShellProfile::ALL` is a layout fact, not something a keymap entry should
carry.

**D2 — the handlers are thin on purpose.** Each `on_select_*` is one line into `select_profile`.
The refusal rules are its: the notice on a temporary workspace, the no-op on the profile already in
force, the in-memory save with a notice on a failed persist. Duplicating any of them per chord
would be three places for the menu and the keyboard to drift apart.

**D3 — the menu row names its chord.** Each profile row in the document menu carries a trailing
hint — `⌘⌥S` on macOS, `Ctrl+Alt+S` elsewhere — in muted type smaller than the label. The hint is
not documentation; it is the same fact in the same place the reader meets the row, so the keyboard
route is discoverable without opening Settings. The check slot keeps its place at the leading edge,
so the row still answers "which profile is in force" and now also answers "how would I get there
without the pointer".

## Consequences

* A chord to a profile already in force changes nothing — `select_profile` treats it as a no-op, so
  `Cmd+Alt+S` in Standard is not a metadata write.
* The hints are static strings that name the bindings; the audit guard pins both spellings against
  the keymap's six lines, and the keymap test pins the separation from the heading digits.
* The hint is quiet type at the trailing edge of a 232 px menu; on Windows/Linux the longer
  `Ctrl+Alt+S` spelling is the widest thing in the row and the label absorbs the difference as the
  flexible child.
