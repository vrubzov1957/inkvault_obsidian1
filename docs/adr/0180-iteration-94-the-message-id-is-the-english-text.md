# ADR-0180: Iteration 94 — the message id is the English text

- Status: Accepted
- Date: 2026-10-23

## Context

Every label in the interface was an English string literal in the render code, and there was no way
to display the interface in another language. The reader asked for the layer to be prepared and every
label routed through it, with English staying the active language, and — deliberately — *without*
translating the Russian catalog yet, because the English text is still moving and a translation
written now is a translation rewritten next week.

That constraint shapes the decision more than the localization requirement does: whatever is built
has to be complete and correct **while no translation exists**, and adding one later has to be a data
change rather than a code change.

## Decision

**`tr("Editor width")`, not `tr("settings.editor_width")`. The source language is the key.**

| Consequence | Why it decides the design |
|---|---|
| A missing translation cannot become a blank label | The fallback is the id, and the id is a finished English sentence. There is no failure mode that shows `settings.editor_width` or nothing at all — which matters most in exactly the state this build ships in, where *every* message is missing from the catalog. |
| English needs no file | English is the identity function, so there is no `en.json` to fall out of step with the source. The source **is** the English catalog: 508 ids, counted by `scripts/i18n_catalog.py`. |
| A label keeps its text beside its code | A wording change is a one-line edit, not a two-file edit, and the reviewer sees the sentence in the diff. |
| The existing audit survives | Many of the ~950 guards assert on UI *text* (`grep -q "Preparing…"`). `tr("Preparing…")` still contains the literal. A key-based catalog would have invalidated all of them at once. |

Rejected alternatives:

- **Key-based catalogs with an `en.json`.** Two files to edit per wording change, an id namespace to
  maintain, and a missing key is a blank label — the failure mode above, in the one state this build
  is actually in.
- **A `t!()` macro.** Nothing needs it: `tr` is a function, and `tr_args` takes a slice of pairs. A
  macro would add a second way to spell the same call and hide the ids from a literal-only checker.
- **A localization crate** (`fluent`, `rust-i18n`, `gettext`). Each brings a format, a parser and a
  runtime to a project that needs a `HashMap` lookup; `fluent`'s plural and gender machinery has no
  user yet. The layer is ~200 lines and is tested against its own contract.
- **Translating now.** Explicitly out of scope by the reader's instruction; the catalog is `{}`.

## The shape

| Piece | Decision |
|---|---|
| `tr(msgid) -> &'static str` | One relaxed atomic load, then a `HashMap` hit. `tr` runs ~500 times per paint, and `&'static str` lets a call site pass the result to `.child()`, to a `&'static str` field or to `.into()` with no allocation. |
| the table | `OnceLock<Vec<Table>>`, every string `Box::leak`ed once at first use: a bounded, one-time allocation the size of the catalog, in exchange for a lock-free read path. No `Mutex`, no `RwLock`, no per-frame clone. |
| `tr_in(language, msgid)` | The pure half, and the one tests use. A test asserting through `tr` would depend on process-wide state and race every other test in the binary — the tests run in threads. |
| `tr_args(msgid, &[("name", value)])` | The **translated** template is substituted, so `"Saved {n} notes"` and its translation can put the number in different places. A caller names the slot instead of building the sentence around it. |
| `set_language` | A request, not a command: a language with no catalog is demoted to English **here**, at the request. One place decides, so the settings file, the picked button and the text on screen cannot disagree — the same rule `AppSettings::normalize` applies to a right-pane mode whose feature is off. |
| `is_available` / `available` | English always; any other language exactly when its catalog holds at least one message. An empty catalog is not a broken catalog — it is the honest state of a language nobody has translated, and this is what keeps the picker from offering a button that changes nothing. |
| `catalog_source` / `index_of` | Exhaustive `match`, no `_` arm. A new `Language` variant must fail to compile until it has a table *and* an index; a catch-all would let it read another language's catalog, silently, because every table is non-empty. |
| where the type lives | `Language` is in **core**, because the preference is persisted in `AppSettings`. The strings are in **app**, because the core has no interface. `serde(default)` and no schema bump: an absent field and `"en"` mean the same thing. |

## Consequences

- The gettext cost is real and accepted: rewording an English message retires its translations. That
  is made **visible** rather than silent — `scripts/i18n_catalog.py --check`, run by the audit, names
  every catalog entry no `tr` call uses any more, every duplicate key, every `tr(computed)` call, and
  every translation whose `{slots}` disagree with its message id.
- The Settings row is **not drawn** while `available()` holds one language. It is not hidden behind a
  flag or a `cfg`: the moment a catalog holds a message the row appears, with no code change to find.
- One string is never translated: a language button is labelled `Language::native_name()`, in its own
  language, because a reader who has landed in a language they cannot read has to recognise their own
  in the list.
- Nothing guards "every user-visible string goes through `tr`". Deciding that from source text means
  classifying literals — font names, theme names, paths, element ids — and a guard that has to be
  taught exceptions weekly gets weakened instead of fixed. A label written without `tr` stays English,
  which is the active language, so it fails visibly in the first translation rather than silently in
  the code.
