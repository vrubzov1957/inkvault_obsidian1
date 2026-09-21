# macOS MVP release checklist

Release target: macOS 15+, Apple Silicon, signed/notarized DMG.

- `just release-check` passes on the release commit.
- Working tree and `Cargo.lock` are clean/committed.
- Version in workspace and `packager.json` match release tag. Packaging refuses to run when
  they drift, because `scripts/packager_config.py --print-version` compares the two.
- Real GUI smoke: launcher, folder picker, file tree, tabs, typing, IME, autosave, conflict, Quick Open, global search.
- 5 MB note and 20k-note benchmark smoke have no new unbounded foreground path.
- `INKVAULT_REQUIRE_NOTARIZATION=1 just package-macos` succeeds: the bundle is Developer ID
  signed, and both the bundle and the disk image carry a stapled notarization ticket.
- `just verify-macos` passes against the artifacts that are about to be published.
- `target/dist/macos-<arch>/INSTALL.txt` describes the signature state that was actually produced.
- DMG opens under a clean macOS test account.
- No automatic updater/network request is present.
- Release notes name known limitations and data-safety changes.
