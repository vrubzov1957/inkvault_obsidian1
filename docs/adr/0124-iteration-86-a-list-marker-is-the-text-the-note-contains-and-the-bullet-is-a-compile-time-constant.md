# ADR-0124: Iteration 86 — a list marker is the text the note contains, and the bullet is a compile-time constant

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing formally, because the rule it replaces was never written down as a decision. It
  retires a **behaviour** that the display-map projection had always performed: the inactive
  unordered-list marker collapsed to `• ` through a `VisualRun::Replacement`. The nearest written
  statement about that run is a premise rather than a rule — ADR-0055 §18, which says

  > A collapsed run draws *one* visible token for a whole source range — the `• ` a list marker
  > becomes, the `IMAGE · x` an embed becomes, the ` ` a soft line break becomes — so there is no
  > per-byte rendering of it to map a partial match onto.

  That sentence stays true: this ADR removes one *member* of the set it enumerates, and leaves the
  rule about how a collapsed run answers a range set untouched. The embed and the soft line break are
  still collapsed runs.

## Context

Two reports, one cause.

The reader asked for the `-` / `*` substitution to be **removed** from the preview, and asked
specifically that the switch be a **code constant** rather than a setting, "so we can change it later
by recompiling". The second report came with the first: **text at the start of a bullet cannot be
selected** by dragging.

Both are the same mechanism. `project_line_with_reveal` turned an inactive list marker into

```rust
VisualRun::Replacement {
    source: SourceOffset(base + marker_start)..SourceOffset(base + marker_end),
    label: super::LIST_BULLET_LABEL.to_owned(),
}
```

A `Replacement` is *one visible token standing for two source bytes*. Selection is a pair of source
offsets mapped through the visible projection, so the marker is a token with no interior: a drag whose
anchor lands on it has no byte to grow from on the left, and the drag does not start. The marker was
also not *the reader's text* — a note containing `- item` displayed `• item`, and the only way to
learn that the file said `-` was to put the caret on the line and watch the marker change spelling
under the cursor.

The two behaviours were also fused in one `if`: the reveal branch (active line, literal marker) and
the substitution branch (inactive line, bullet) were separate arms with the same body except for the
run kind. There was no way to keep the accent style, which iteration 73 added to the marker, and drop
only the substitution.

## Decision

**An inactive list marker is projected as ordinary text carrying `TextStyleId::ListMarker`; the
bullet substitution is one compile-time constant, and it is off.**

```rust
pub const LIST_BULLET_SUBSTITUTION: bool = false;
```

- The two marker arms are **merged**. The marker is split out of the inline projection either way —
  which is what lets it carry the accent colour on its own — and only the *run kind* answers to the
  constant:

  ```rust
  if !reveal.line_active && super::LIST_BULLET_SUBSTITUTION {
      runs.push(VisualRun::Replacement { .. label: LIST_BULLET_LABEL.to_owned() });
  } else {
      push_text(&mut runs, line, marker_start, marker_end, base, TextStyleId::ListMarker);
  }
  ```

- **A constant, not a setting.** It is a presentation choice of the whole editor, not a property of a
  vault: two vaults open in one window would otherwise disagree about what a note looks like, and the
  settings file would carry a field whose only effect is to make the editor lie about the bytes. The
  constant is `pub` and re-exported from `display_map`, so flipping it is one line and every
  consumer — the projection, the app's styling, the hit-test and the golden tests — follows it.

- **`LIST_BULLET_LABEL` stays.** It is still the label the substitution would draw, and the constant
  that names it is still the reason the bullet cannot silently lose its colour. Deleting it would make
  the on-position of the switch a re-derivation rather than a value.

## Consequences

- **The marker selects like any other character.** It is two source bytes of `Text` with their own
  x-positions, so a drag that starts on the `-` anchors on a byte and extends — which is the second
  half of the report, fixed by the same change.
- **The note looks like its own bytes.** `- item` reads as `- item` on an inactive line, accented, in
  the same token the active line already used. The active/inactive difference is now the marker's
  *colour role* and nothing else, which is the one thing the editor can honestly change about text it
  is not editing.
- **One fewer run kind on the hot path.** An inactive list line no longer allocates a `String` label
  per marker; it pushes a borrowed text run. Small, but it is the same code path as every other line.
- **The switch is untested in its on-position by the app, and that is deliberate.** The golden tests
  derive the expected marker from the constant rather than pinning `• `, so both positions are
  expressible; `cargo test` exercises the off-position because that is what ships.

## Verification

- `a_collapsed_list_marker_follows_the_substitution_constant` drives the projection through the
  public API and asserts the marker the *constant* asks for, in both the visible text and the run
  kinds — so the test cannot pass by hard-coding either spelling.
- `inactive_unordered_list_marker_keeps_its_source_range` pins the invariant that actually matters and
  that the old test only accidentally covered: the marker addresses its own two source bytes whether
  it is a `Replacement` or a `Text` run. Pinning the run kind instead of the address is what made the
  constant unflippable.
- `list_projection_exposes_hanging_indent_after_task_marker` derives its expected marker from the
  constant, so the hanging indent of `- [ ] ` is measured against the bytes that are actually there.
- Probed by mutation: flipping `LIST_BULLET_SUBSTITUTION` to `true` turns the audit guard
  *inactive list marker stays source-addressable while substitution is off* red.
