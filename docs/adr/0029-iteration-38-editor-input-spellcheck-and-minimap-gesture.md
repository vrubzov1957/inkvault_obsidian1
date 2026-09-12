# ADR-0029: Iteration 38 editor input, macOS spellcheck and minimap gesture ownership

- Status: Accepted
- Date: 2026-09-12
- Supersedes: narrow input/reveal assumptions in ADR-0023/0024 and the pre-drag minimap interaction from ADR-0022

## Context

Iteration 38 starts from target compile diagnostics plus concrete editor interaction defects. The
issues are related by ownership rather than by a need for a new editor or renderer:

- caret movement can cross a boundary between shaped visual rows and rope logical rows, so a visual
  hit test that maps two adjacent rows to the same source byte must not consume the key event;
- edit-driven caret reveal occurs after projection/list geometry changes, while ordinary keyboard
  navigation should not use the same coarse list reveal because it can snap the viewport backwards;
- the virtual filename is an editor-like surface but must not create a second visible caret or a
  second text model;
- minimap click-to-jump and scrollbar-like viewport dragging are two gestures over the same painted
  surface and need an explicit threshold/state transition;
- native spelling is operating-system behavior. It must not block GPUI, fork the text authority or
  introduce an unsafe Objective-C FFI island merely to access the first macOS implementation.

The current workspace forbids unsafe code, uses one editor model plus one GPUI `ListState` scroll
authority, and has no existing Objective-C bridge dependency. GPUI 0.2.2 exposes wavy underline
styling, while AppKit exposes `NSSpellChecker`. Apple also exposes media playback commands through
`MPRemoteCommandCenter`, but a correct integration requires a long-lived native target/action
lifetime rather than a fire-and-forget scripting call.

## Decision

### Caret movement and reveal

- The rope editor owns terminal logical-row behavior: Down with no row below lands at the end of the
  document; Up with no row above lands at byte zero.
- The shaped visual-row mover is preferred while its paint-ready geometry is available. If the
  attempted move resolves to the same source byte, the key falls through to the rope logical-row
  mover instead of being swallowed.
- Edit-driven reveal is deferred until the new projection/layout is available. Enter may vertically
  center a low caret (subject to document/scroll clamps); ordinary platform text input only follows
  the viewport edge so soft-wrap typing stays visible without gratuitous recentering.
- Keyboard navigation does not use a coarse `scroll_to_reveal_item` fallback for an unmeasured row.
  It follows known row bounds or advances one bounded fallback row in the requested direction, which
  avoids the reverse-scroll snap observed while navigating back upward.

### Virtual filename editing

- Rename remains the existing host-owned `RenameEdit` state. No second input widget/model is added.
- While rename state exists, the content-editor caret is not painted. The rename surface is the only
  visible text caret.
- Committing an empty rename chooses a collision-free host default (`Untitled`, `New Folder`, then a
  numeric suffix) and proceeds through the ordinary rename flow instead of rejecting the action.
- Pointer hit testing is clamped explicitly to the shaped title bounds so reverse drag can reach byte
  zero. Double click selects the clicked word class; triple click selects the entire filename.

### Creation scope

- Global creation (`Cmd/Ctrl+N` and file-toolbar create controls) targets the vault root.
- Folder/file context-menu creation passes an explicit parent derived from the clicked tree node.
  The selected-node model is not allowed to silently alter the global creation target.

### Tree toolbar and metadata hover

- The folder-collapse control is a two-state aggregate action: if any folder is expanded it collapses
  all folders; when none are expanded it expands all folders.
- Tree toolbar controls expose action tooltips, and the aggregate control's tooltip reflects the
  action that will happen on the next click.
- File and breadcrumb metadata tooltips keep GPUI's supported tooltip surface and add a small
  positive offset so the card does not cover the name under the pointer.

### macOS spellcheck

- `AppSettings.spellcheck` is persisted in settings schema 10 and defaults on only for macOS.
- Spelling requests are revision-bound snapshots processed by a dedicated bounded background worker;
  stale results are discarded by document/revision identity before decoration.
- The first platform adapter invokes AppKit `NSSpellChecker` through macOS JXA in a background
  process. AppKit's UTF-16 ranges are converted back to canonical InkVault UTF-8 source offsets.
  This keeps `unsafe_code = "forbid"` and does not add a native FFI dependency.
- Misspellings are a decoration only. They compose with syntax/search/selection highlights and use a
  GPUI wavy error-color underline. Fenced/whole-document code and replacement runs are excluded.

### Minimap gesture

- Minimap click does not jump on mouse-down. Mouse-up without a drag animates toward the resolved
  source line through a short bounded easing sequence.
- A drag can start only when the press began on the painted viewport marker and pointer travel
  crosses a small threshold. The marker's hit geometry is derived from the retained minimap window,
  not from whole-document ratios.
- During drag, the existing editor `ListState` remains the sole scroll authority and receives its
  scrollbar-drag lifecycle calls. Click animation and direct drag invalidate each other by a
  generation counter.

### OS media controls

A fake or partial `MPRemoteCommandCenter` integration is not accepted in this iteration. Correct
remote play/pause handling needs persistent native target/action lifetime and must be implemented
through a safe, testable native bridge. Adding an Objective-C dependency or unsafe FFI without a
Rust/macOS build environment would cross the repository's safety/dependency boundary without
verification. The existing TTS transport remains unchanged until that bridge is designed and tested.

## Consequences

- Cursor behavior has one source-of-truth path at each layer and no longer dead-ends at a shaped
  same-byte transition.
- Enter/soft-wrap edits can keep the insertion point visible without reintroducing coarse navigation
  snaps.
- Filename editing behaves like a conventional text field while retaining the existing virtual-title
  architecture.
- Native macOS dictionaries are available without blocking the UI thread or adding unsafe Rust, at
  the cost of a background `osascript` process per debounced newest revision.
- Minimap click and viewport drag no longer compete for the same mouse-down action.
- OS media-key / Control Center integration remains explicitly deferred rather than represented as
  complete when the required native lifetime bridge cannot be validated here.

## Primary-source check

The platform/API portions were rechecked against current primary documentation for AppKit
`NSSpellChecker`, MediaPlayer `MPRemoteCommandCenter`, and GPUI 0.2.2's `UnderlineStyle` before the
implementation choice. The architectural decision remains macOS-first and does not infer equivalent
Windows/Linux behavior from those APIs.

## Verification

Source audit guards pin the editor edge behavior, exclusive rename caret, explicit creation scope,
settings/revision-bound spellcheck, wavy decoration, aggregate tree action and click-vs-drag minimap
state. Native Rust fmt/test/clippy/build and macOS GPUI/AppKit runtime verification remain mandatory
on a target host because this artifact environment has neither a Rust toolchain nor macOS runtime.
