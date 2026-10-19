# ADR-0123: Iteration 85 fourth — media in history goes through Git LFS, configured once and locally

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. It attaches a storage strategy to the media opt-in of
  [ADR-0122](0122-iteration-85-third-the-timed-auto-commit-commits-content-not-bookkeeping.md); it
  does not widen what the timer commits.

## Context

ADR-0122 makes media an explicit choice (`git_auto_commit_media`, off by default) because a 15-minute
timer must not fold a 40 MB video into history on its own. Once the reader does ask for media,
though, the honest question is *where the bytes go*: a picture-heavy vault in plain Git history is
history nobody can clone cheaply, and every later edit of a PNG adds another copy of it.

Git LFS is the answer the platform already provides, and the workspace already depends on the `git`
binary rather than on a library — `git lfs` is the same kind of dependency: present or absent, and
the app must behave in both worlds. The reader asked for LFS "если не очень сложно"; the mechanism is
small *if* it is limited to what Git reads:

- `git lfs install --local` writes the clean/smudge filters into the **repository's** config;
- a `filter=lfs` line in `.gitattributes` is what routes an extension to those filters.

Neither requires parsing LFS output, tracking objects, or owning a store.

## Decision

**When a media commit is about to happen, the repository is configured for Git LFS once, locally, and
the mapping is committed with the media it routes.**

- `ensure_media_lfs` runs only inside the timed auto-commit, and only when the scope is
  `NotesConfigAndMedia` **and** the filtered changes contain at least one path whose extension the
  mapping covers (`is_media_path`, the same list the block is written from). A note commit therefore
  never touches the mapping, a vault without media never grows a `.gitattributes`, and the script or
  imported settings file that the media scope also commits never configures LFS.
- It runs only when `git lfs version` answers (`git_lfs_available`). If LFS is absent, the media is
  committed as ordinary blobs: the reader asked for media in history, and the smaller promise is the
  one that cannot break a clone. LFS failing for any other reason is treated the same way.
- `git lfs install --local` — never the global config. A vault is a repository; the reader's machine
  is not the app's to reconfigure.
- The managed block in `.gitattributes` starts with `# InkVault: media through Git LFS` and covers
  the four image kinds the vault itself creates (`png`, `jpg`, `jpeg`, `webp`, `gif`) plus the media a
  reader commonly drops in (`bmp`, `tiff`, `tif`, `svg`, `mp3`, `m4a`, `wav`, `mp4`, `mov`, `webm`,
  `pdf`). The marker is the idempotence key: a configured repository is never rewritten, and a
  `.gitattributes` the reader wrote for their own patterns is appended to, never replaced.
- The mapping is staged **in the same commit as the first media it routes**, so the history that adds
  a pointer also records why it is a pointer. A mapping that is not yet in `HEAD` still works for the
  commit being made — attributes are read from the working tree — which is what makes one commit
  enough.
- The outcome is visible: `CommitOutcome::notice()` says `Committed, media via Git LFS` when the
  media travelled through the filter, and `Committed all Git changes` when it did not.

## Consequences

- **A media commit costs a pointer.** `git show HEAD:media/pic.png` returns
  `version https://git-lfs…`; the bytes live in `.git/lfs` and reach a remote only with `git lfs
  push`, which the app does not do (it has no remote story at all — that is the reader's own Git).
- **The first media commit writes two files.** `.gitattributes` and the media itself. Both are
  explained by the commit message the timer uses, and the mapping is the reader's to edit.
- **No LFS, no loss.** Without `git lfs` installed the same commit happens against ordinary blobs.
  The app reports what it did through the notice rather than refusing the reader's choice.
- **Notes are unaffected.** No note commit ever configures LFS, and `.gitattributes` is never written
  by a tick whose scope is `NotesAndConfig`.

## Verification

- `media_lfs_is_configured_once_and_only_when_git_lfs_answers` runs the real binary on this host
  (skipping when it is absent): the first pass writes, the second returns `false`, the marker appears
  exactly once, and the committed blob of a PNG starts with `version https://git-lfs`.
- `media_scope_configures_lfs_only_when_the_commit_holds_media` pins the narrower half: a script
  committed under the media scope leaves no `.gitattributes` behind.
- Probed by mutation: removing the `.gitattributes` staging turns the LFS guard red.
- Measured: `git lfs version` → `git-lfs/3.8.0 (GitHub; darwin arm64; go 1.27.0)` on this host, so the
  test is a live one rather than a skipped branch.
