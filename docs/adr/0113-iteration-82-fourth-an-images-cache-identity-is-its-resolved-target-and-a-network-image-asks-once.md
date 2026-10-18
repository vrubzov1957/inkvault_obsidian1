# ADR-0113 — Iteration 82 fourth: an image's cache identity is its resolved target, and a network image asks once per note

**Status:** accepted

**Supersedes:** the implicit rule that only a `data:` URI can be painted as an embedded image.

---

## Context

`![desc](https://habrastorage.org/…)` painted the literal text `IMAGE`; a local `![](media/x.png)`
painted nothing; a `data:image/png;base64,…` painted, but its identity was the only identity the
display map had.

## Decision

**D1 — identity is the *resolved* source.** A data URI keeps the projection's `content_key` — that
key exists so megabytes are not hashed per frame. A file or URL target is hashed from its **resolved**
identity (`resolve_image_target`, which turns a relative target into a note-relative path): the same
string `media/a.png` in two notes is two different pictures, so a shared key would be wrong, and a
hash of a path is cheap enough to compute per frame.

**D2 — one decoder.** `decode_image_bytes` (the `image` crate, `png`/`jpeg`/`webp`/`gif`) is the only
decoder. A local file is read through a metadata-checked 32 MiB cap; a remote one is fetched through
the same `curl` edge every other network byte uses, with the same timeouts and the same
`--noproxy *`.

**D3 — a network image asks once per note, and the answer persists.** When a note first shows a
network image, the reader chooses: ignore rendering, load from the network (Obsidian's default), or
download every network image into `media/` and rewrite the links. The choice is `NetworkImagePolicy`
in the vault metadata (schema stays 3 — the field is additive), seeded lazily and asked once.

**D4 — the localiser refuses to rewrite a moved note.** The rewrite is computed against the revision
the reader saw. If the note changed while images were downloading, the downloads land in `media/`
and the links are *not* rewritten — the progress row says so before the refusal happens, and a
rewrite that would silently splice new text into an edit in progress is refused outright.

**D5 — the extension comes from the bytes.** A downloaded file is named by its URL stem plus a
content hash, and its extension is decided by `image::guess_format` on the bytes: URLs lie
(`photo.php`, no extension at all), and a `.svg` is not decodable here.
