# Bundled fonts

InkVault embeds a small deterministic native font pack and registers it through GPUI's own
`TextSystem::add_fonts` during application startup. This is not a web-font subsystem and the font
files never become vault/document data.

Bundled families:

- **Inter** — variable roman + italic (`opsz,wght`). Default for interface, tree and editor.
- **JetBrains Mono** — variable roman + italic (`wght`). Default for fenced code and numbering.
- **PT Sans** — Regular, Bold, Italic, Bold Italic. Retained as a compatibility/selectable family.

**PT Mono is no longer bundled.** It remains a valid font setting and appears in the selector when
the operating system font catalog reports it. PT Sans is also discovered from the operating system
when installed; the bundled PT Sans faces keep old explicit selections deterministic on clean
machines.

The source packages were supplied for Iteration 22. Every bundled family is redistributed under
SIL Open Font License 1.1; the corresponding unmodified `OFL.txt` is stored beside its payloads.
The `manifest.toml` records exact byte sizes and SHA-256 hashes for delivery verification.

System-installed fonts are discovered asynchronously and appended to the selector. Bundled Inter
and JetBrains Mono therefore remain available for the new defaults even on a clean machine.
