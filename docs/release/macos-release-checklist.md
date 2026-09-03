# macOS MVP release checklist

Release target: macOS 15+, Apple Silicon, signed/notarized DMG.

- `just release-check` passes on the release commit.
- Working tree and `Cargo.lock` are clean/committed.
- Version in workspace and `packager.json` match release tag.
- Real GUI smoke: launcher, folder picker, file tree, tabs, typing, IME, autosave, conflict, Quick Open, global search.
- 5 MB note and 20k-note benchmark smoke have no new unbounded foreground path.
- Developer ID signing succeeds.
- Apple notarization succeeds and ticket is stapled.
- DMG opens under a clean macOS test account.
- No automatic updater/network request is present.
- Release notes name known limitations and data-safety changes.
