# ADR-0122: Iteration 85 third — the timed auto-commit commits content, and asks before it commits media

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. It narrows the scope ADR-0025 and handbook 35.12 gave the timed auto-commit
  ("may stage only paths present in the status snapshot used for that operation") without changing
  what a manual commit does.

## Context

The reader's vault at `/Users/user/Desktop/1212` holds fifteen commits that contain no note:

```
a24033a InkVault automatic commit   -  -  .inkvault/.DS_Store
2364f70 InkVault automatic commit   4  4  .inkvault/vault.json
61a289e InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: true -> false)
ee5bbd4 InkVault automatic commit   1  1  .inkvault/vault.json   (sidebar_visible: false -> true)
…
```

The reader's reading of that was precise: "есть коммиты у файлов даже когда 0 изменений было
относительно предыдущего". Two different things were behind it, and they need different answers:

1. **The snapshot was unfiltered.** `commit_all` staged every row `git status` reported, and
   `.inkvault/vault.json` is a path like any other. A theme pick or a sidebar toggle rewrites it and
   the next tick committed that line. `.DS_Store` arrived the same way — the vault scanner already
   refuses to list it as a file, Git does not refuse to track it.
2. **A status row is not a change.** `git status` reports what *may* differ; the index is the
   authority on what actually does. A file rewritten byte for byte, or a mode-only difference this
   platform does not record, left the index equal to `HEAD`, and the old path turned that into
   `Git exited with status 1: There are no staged changes to commit` — an error the reader did
   nothing to earn.

The reader also settled the scope, which the timer had no business deciding alone: **notes and the
vault's own config are what history is for, media is their call, and `.inkvault/trash/` is always
content** — a rescued deletion is the pairing ADR-0110/0111 promise, and a trashed picture has to
travel whatever its extension.

## Decision

**The timed auto-commit commits notes, the vault config and the trash, adds media only when the
reader asks, and makes no commit when the index did not move.**

- `AutoCommitScope` is a typed parameter of `commit_all`, filled from
  `AppSettings::git_auto_commit_media` at the moment the tick fires:
  - `NotesAndConfig` (default): `.md` notes and `.inkvault/vault.json`.
  - `NotesConfigAndMedia`: the same, plus everything else the vault holds — pictures, PDFs, audio,
    video and the other non-note files.
- `auto_commit_keeps` answers in three steps, in this order: **OS junk is never committed**
  (`.DS_Store`, `Thumbs.db`, `desktop.ini`, compared by whole file name, so a note named
  `desktop.ini` is still a note); **the vault config, anything under `.inkvault/trash/` and every
  `.md` are always committed**; **everything else follows the scope**.
- After `git add`, `staged_changes_exist` asks the **index** whether it holds anything. If it does
  not, the tick ends with no commit and **no notice** — a timer the reader did not ask to fire must
  not report that it did nothing.
- The filter applies to the timer only. A manual commit still commits exactly what the reader staged,
  `vault.json` and `.DS_Store` included. Skipped rows stay visible in the Source Control panel, so
  the app never decides that a change does not exist; it decides only that the *timer* will not
  record it.

## Consequences

- **An idle tick writes nothing.** A sidebar toggle still changes `vault.json` and is committed on
  the next tick — the reader asked for the vault's config to be in history — but a tick where the
  config and the notes are unchanged produces no commit at all.
- **Media waits for the reader.** With the default scope a pasted picture appears in the panel and
  stays there until the reader commits it or turns on "Media in automatic commits". This is the
  deliberate answer to a 15-minute timer: it must not fold a 40 MB video into history on its own.
- **The trash is unaffected.** A rescued deletion commits its copy whatever the extension, so
  iteration 83's promise survives a default that leaves live media alone.
- **The panel is the honest surface.** `.inkvault/vault.json`, a `.DS_Store`, an imported
  `.obsidian/*.json` or a helper script that the timer declined to commit is still a row the reader
  can stage — the timer's declining is not the app hiding it.
- **Manual commits are unchanged.** `commit_staged` still commits whatever was staged.

## Verification

- `crates/app/src/git/command.rs` gains four tests: a `.DS_Store`-only tick commits nothing and
  leaves the row dirty; the vault config is committed when it changed and an idle tick is silent; a
  picture is left alone under `NotesAndConfig` and committed under `NotesConfigAndMedia`; a trashed
  picture is committed under the default scope.
- `staged_changes_exist_answers_false_when_the_index_matches_head` pins the probe's two answers.
- The existing trash tests, which drive `commit_all` end to end, stay green — the proof the filter
  did not swallow the rescue.
- Probed by mutation: `auto_commit_keeps` returning `true` unconditionally turns the three scope
  guards red, and removing the `staged_changes_exist` probe turns the idle-tick test red.
