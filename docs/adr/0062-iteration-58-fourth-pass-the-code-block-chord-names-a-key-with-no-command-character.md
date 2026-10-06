# ADR-0062 — Iteration 58 fourth pass: the code block chord names a key the Command layout has no character for

**Status:** accepted

**Supersedes:** nothing. This record creates a rule that did not exist: the code block's chord was never
recorded in an ADR and never covered by a guard, which is exactly why it could be wrong for a year without
anything noticing. Every rule in ADR-0059, ADR-0060 and ADR-0061 stands.

## Context

Iteration 58's request 4 was "`Cmd+§` turns the selection into a fenced code block". The command, its routine
and the chord already existed; the pass fixed a *different* defect (the missing Markdown guard, which became
`markdown_formatting_document()`). The chord itself was taken as given.

Then the reader reported that the chord **does not work on their machine** — pressing `Cmd` and the key above
Tab does nothing. That key is `ё` on their layout. The obvious reading is "the app hardcodes `§`, so add
`cmd-ё`". That reading is wrong, and it was measured rather than argued.

### What was measured

GPUI names a keystroke by the character macOS derives for the **physical key** under the *Command* layout, and
the keymap matches on that name alone:

* `parse_keystroke` (`gpui-0.2.2/src/platform/mac/events.rs:297`) replaces the keystroke's `key` with
  `chars_for_modified_key(keyCode, CMD_MOD)` whenever Command is held;
* `Keystroke::should_match` (`src/platform/keystroke.rs:82`) has one fallback — comparing the *binding's* key
  against the typed `key_char` — and macOS sets `key_char = None` whenever control, Command or fn is down, so
  under Command the `key` string is the whole story;
* `Keystroke::parse` (`:120`) splits on `-`, so the binding's key is whatever the user wrote.

A Swift replica of `chars_for_modified_key` (the same `UCKeyTranslate` call over the layout data from
`TISCopyCurrentKeyboardLayoutInputSource`) run against the two layouts installed on the reporting machine:

| layout | keycode 10 — the key above Tab | keycode 50 — the key left of `1` on ANSI |
|---|---|---|
| ABC | none `§`, shift `±`, **cmd `§`** | none `` ` ``, shift `~`, **cmd `` ` ``** |
| **Russian – PC** | none `ё`, shift `Ё`, **cmd — empty** | none `]`, shift `[`, **cmd `` ` ``** |

So on Russian – PC the key above Tab is keycode 10, and **macOS itself gives that key no Command character at
all**: the layout's command table has no entry for it, and `UCKeyTranslate` returns zero characters. GPUI
therefore builds `Keystroke { key: "", modifiers: { platform } }`, and:

* `cmd-§` does not match — the typed key is not `§`;
* `cmd-\`` does not match — it is not `` ` `` either;
* **`cmd-ё` would not match either**, because `ё` never reaches the keymap while Command is down.

A full scan of keycodes 0–127 confirms the signature: on Russian – PC the only *printable* key whose Command
translation is empty is keycode 10. (The other empty entries are modifier and function keys, which GPUI names
from the `NSF1..NSF35` and arrow constants, so they never arrive as an empty key. On ABC there is no printable
key with an empty Command translation at all.)

The chord had **no guard and no ADR**, so nothing in the four gates could have caught this: the binding was
present, spelled correctly, and dead.

## Decision

### The empty key is the name

`bind` gains two bindings beside the existing ones:

```rust
KeyBinding::new("cmd-", ToggleCodeBlock, None),
KeyBinding::new("ctrl-", ToggleCodeBlock, None),
```

`"cmd-"` parses to `Keystroke { key: "", key_char: None, modifiers: { platform: true } }` — the parser consumes
`cmd` as a modifier and the trailing empty component becomes the key — so the binding names **exactly the keys a
layout gives no Command character**, which on Russian – PC is precisely the key above Tab. The three spellings
are three different keys, not one repeated: `§`, `` ` ``, and the empty key.

This is a rule and not a table. A table of per-language spellings would have to be extended for every layout
nobody has heard of, and — as the measurement shows — could not be completed even in principle, because for
some layouts there is no character to name. The empty key is the *only* name that can reach those keys.

### The rule is written where it is used, and pinned by a test

An empty key in a list of chords reads as a typo. The binding therefore carries the rule, the keycode, the
layout, the measured fact, and the spelling that looks like the fix but cannot work.

`the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for` asserts the parser behaviour the
binding depends on: `Keystroke::parse("cmd-")` yields an empty key with only Command set, and the two
character-named spellings still name their own characters. Without that test the binding would be an
unverifiable claim about a parser quirk; with it, a GPUI change that rejects or reinterprets the empty key turns
into a red test rather than a silently dead chord.

### What this rejects

* **`cmd-ё`.** It cannot fire: under Command the `ё` key never produces `ё`. It would be dead code that looks
  alive, and it would suggest the chord works on that layout.
* **A per-language table of spellings.** Incomplete by construction (see above), and it is the hardcoding the
  report asked to avoid.
* **Matching the physical keycode with a local `NSEvent` monitor.** This is the literal fix — layout-proof by
  construction, and it would also cover any layout where the Command translation is empty for a reason we have
  not seen. It is rejected *for now*, not on principle: it needs a new platform module, `objc2-app-kit`'s
  `NSEvent` feature (currently off — the crate is present only for `NSPasteboard`), an unsafe FFI surface, and
  it is macOS-only, all for one chord. It is the recorded fallback if the empty key proves unreliable in
  practice — the one part of this decision that cannot be settled by reading, see Verification.
* **A named-key chord** (a function key, `Enter`, an arrow). Layout-independent and provably stable, but it is a
  *different* key: the reader's expectation is the key above Tab, and the chord's whole point was to sit there.

## Consequences

* The chord reaches the key above Tab on every layout that gives it no Command character, including layouts
  nobody has enumerated — the condition is structural, not a list.
* On a layout where **no** printable key has an empty Command translation (ABC, for instance) the two new
  bindings can never fire. They are inert, not wrong.
* If some layout gives *several* printable keys an empty Command translation, the binding fires for all of
  them. On the layouts measured there is exactly one, and the failure mode is a chord that does something on a
  key the reader did not expect — visible immediately, and the fix would be the keycode monitor.
* The chord now has a decision record and a guard, so the next change to it has to argue with this one.

## Verification

* `scripts/source-audit.sh` guard `Iteration 58 the code block chord can name a key the command layout has no
  character for` (new): pins all six bindings (`cmd-`/`ctrl-` × `§`, `` ` ``, empty), the comment's rule and the
  named counter-example `cmd-ё`, and the test's existence plus the two assertions it rests on.
* The guard was proven able to fail with `guard_probe.py` (`cases.iteration-58.json`), including the regression
  this pass fixes: replacing the empty-key binding with a per-language `cmd-ё`.
* `the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for` (new unit test), and
  `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo fmt --all --check`.
* **Not verified, and it cannot be by reading:** whether the event actually reaches the keymap on the reporting
  machine. GPUI's macOS `keyDown` hands a Command press with no `key_char` to the **input context first**
  (`src/platform/mac/window.rs:1709`) and only runs the keymap if the input context declines. That path is
  identical for every working Command chord in the app — `Cmd+C` included — so the expectation is that it
  declines, but it is an expectation, and it is recorded as such rather than as a result. If the chord still
  does nothing on that layout, the keycode monitor above is the next step, and this record already says why.
