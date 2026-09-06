# Bundled fonts

InkVault embeds a small deterministic native font pack and registers it through GPUI's own
`TextSystem::add_fonts` during application startup. This is not a web-font subsystem and the font
files never become vault/document data.

Bundled families:

- **PT Sans** — Regular, Bold, Italic, Bold Italic. Default for interface, tree and editor.
- **PT Mono** — Regular. Default for fenced code and line-number/code-local numbering surfaces.
- **Inter** — variable roman + italic (`opsz,wght`). Available in the font picker out of the box.
- **JetBrains Mono** — variable roman + italic (`wght`). Available in the font picker out of the box.

The source packages were supplied for Iteration 22. Every family is redistributed under SIL Open
Font License 1.1; the corresponding unmodified `OFL.txt` is stored beside its payloads. The
`manifest.toml` records exact byte sizes and SHA-256 hashes for delivery verification.

System-installed fonts are still discovered asynchronously and appended to the selector. Bundled
families therefore remain available even on a clean machine with none of them installed globally.
