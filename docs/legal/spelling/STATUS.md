# Spelling dictionaries and `spellbook` — legal review status

**Subsystem:** spelling & autocorrect (Iteration 72)
**Recorded:** 2026-10-14
**Reviewer:** not assigned — see *Status* below.

This file is the single answer to "may this build ship its dictionaries?" (handbook §18.2, §18.3).
It records one status per component. A **public release of a language without `approved` is
forbidden** (handbook rule S18), and the build-time mechanism that enforces that is the Cargo feature
described in §18.3.

---

## Status

| Component | Status | Consequence while this status stands |
|---|---|---|
| `ru_RU` dictionary (`.aff`, `.dic`) | **`pending`** | `spelling-ru` must be off in a public release build. |
| `en_US` dictionary (`.aff`, `.dic`) | **`pending`** | `spelling-en` must be off in a public release build. |
| `spellbook 0.4.2` (the crate) | **`approved`** | MPL-2.0 is on the allowed list (handbook §4.3); no further action. |
| Bundled licence texts (`licenses/*.txt`) | **`approved`** | Verbatim upstream text, hash-pinned by `spelling_data`. |

**`pending` means exactly this: no lawyer has reviewed this.** Everything below is an engineering
reading of the upstream licence texts, written so that a reviewer has the facts in one place and does
not have to re-derive them. It is not a legal opinion and must not be recorded as one.

---

## What is bundled

Four files, copied verbatim from `LibreOffice/dictionaries` at commit
`67032ee957631908098a72edf48dc81cac27e369`, with a BLAKE3 per file in
`crates/core/data/spelling/SOURCES.toml`. `crates/core/tests/spelling_data.rs` recomputes every hash
from the bytes on disk and from the bytes compiled into the binary, so the record cannot drift from
what ships.

| File | Bytes | Upstream licence, per its own README |
|---|---|---|
| `ru_RU.aff`, `ru_RU.dic` | 71 236 + 3 473 191 | BSD-3-Clause-like (Alexander I. Lebedev, 1997–2008). The README is reproduced at `licenses/ru_RU-README.txt`. |
| `en_US.aff`, `en_US.dic` | 3 205 + 551 762 | SCOWL (Kevin Atkinson), WordNet (Princeton), Ispell affixes (Geoff Kuenning). The README is reproduced at `licenses/en_US-README.txt`. |

## Obligations, and how each is met

| Obligation | Where it is met |
|---|---|
| Retain the copyright notice and the permission text. | `licenses/ru_RU-README.txt` and `licenses/en_US-README.txt` ship in the tree, are hash-pinned by `spelling_data`, and `NOTICE.md` reproduces them for `THIRD_PARTY_NOTICES.html`. |
| Retain the warranty disclaimer. | The same two files, reproduced verbatim. |
| Do not use the author's name to endorse or promote this product. | No InkVault text names the dictionary authors as endorsers. |
| Mark modified versions as modified. | **Not applicable by construction.** The files are byte-identical to upstream, which is what `SOURCES.toml` and `spelling_data` prove. This is why the user's own words go into a separate JSON file and never into the `.dic` (handbook §18.1, decision D16). |
| MPL-2.0 for `spellbook`. | The crate is an unmodified dependency; `just licenses` includes it in `THIRD_PARTY_NOTICES.html`. |

**The load-bearing decision is the "not applicable" row.** If the bundled bytes are identical to
upstream, the marking obligation never arises and cannot be accidentally triggered by a later
dictionary refresh. If somebody edits a `.dic` in place, `spelling_data` fails, and the failure is the
signal that a new review is needed — which is the whole reason the test exists.

## What a reviewer has to decide

1. Whether a BSD-3-Clause-like notice-retention obligation is satisfied by shipping the licence text
   in the binary's notice file and in the source tree, for a desktop application that embeds the
   dictionary rather than distributing it as a separate file.
2. Whether bundling a Russian and an English word list into an application raises any distribution
   question this table does not name.
3. Whether the SCOWL/WordNet/Ispell stack imposes anything beyond notice retention.

## Consequence while the status is `pending`

* `crates/core/Cargo.toml` keeps `default = ["spelling-ru", "spelling-en"]` so that development,
  tests and the calibration harness exercise both languages. The features exist and are forwarded
  from `inkvault-app`.
* A **public release** must build with the languages whose status is not `approved` switched off:
  `cargo build --release -p inkvault-app --no-default-features` plus the features that are approved.
  With both languages off the correction popup offers nothing and the Linux highlight flags nothing;
  the system spell-checking path is unaffected, because it does not use these dictionaries.
* `docs/release/macos-release-checklist.md` carries the item that confirms this before packaging. A
  release built with a `pending` language enabled is a release that violates S18.

## Changing this file

A status is only ever changed *with* a reviewer's name and the date. Changing the **bytes** of a
bundled file additionally needs a new `SOURCES.toml` entry, a `CHANGELOG.md` line and a fresh
review — `spelling_data` fails until the record is updated, which is deliberate.
