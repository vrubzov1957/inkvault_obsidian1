# Bundled spelling dictionaries — notices

InkVault embeds two Hunspell dictionaries in the application binary so that spelling correction
works offline, with no download and no network request:

| Data | Upstream | Licence |
|---|---|---|
| `ru_RU.aff`, `ru_RU.dic` | `LibreOffice/dictionaries`, `ru_RU/` | BSD-3-Clause-like, © 1997–2008 Alexander I. Lebedev. Redistribution is permitted provided the copyright notice, this list of conditions and the disclaimer are retained, **modified versions are clearly marked as such**, and the author's name is not used to endorse derived products without prior written permission. |
| `en_US.aff`, `en_US.dic` | `LibreOffice/dictionaries`, `en/` | SCOWL (© Kevin Atkinson) — use, copy, modify and distribute permitted with the notice retained; affix rules from Ispell (© Geoff Kuenning) under BSD; WordNet (© Princeton University) with the notice retained. |

Both dictionaries are redistributed **unmodified**. The full upstream licence texts are reproduced
verbatim in `licenses/ru_RU-README.txt` and `licenses/en_US-README.txt`, and the exact upstream
commit plus a BLAKE3 hash of every file is recorded in `SOURCES.toml`. `crates/core/tests/spelling_data.rs`
fails if any of those bytes changes.

The exact wording of the upstream terms is the authoritative statement; this file only points at it.
A human legal review of these terms is tracked in `docs/legal/spelling/STATUS.md`, and a language is
only included in a release build when its status there is `approved` (Cargo features `spelling-ru` /
`spelling-en`).

This notice is appended to `THIRD_PARTY_NOTICES.html` by `just licenses` and by the `Release checks`
step of `.github/workflows/release-macos.yml`.
