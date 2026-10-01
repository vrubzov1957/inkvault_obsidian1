# InkVault Iteration 23 — inline title, current-file Spotlight and external-file research

**Date:** 2026-09-06
**Authority:** `inkvault-implementation-foundation-handbook-v1.md` + accepted ADRs.
**Purpose:** record the external behavior checked before implementing Iteration 23 and the narrow mapping into InkVault's existing state flow.

## 1. Obsidian inline title behavior

Obsidian's official Settings documentation describes **Show inline title** as displaying the filename as an editable title inline with file contents. It behaves visually like a heading but does not insert a Markdown heading into the note.

Source checked 2026-09-06:
- https://help.obsidian.md/settings

### InkVault decision

The filename title is presentation/UI state above the editor source. It is deliberately not inserted into `DisplayMap`, Markdown source, line numbering, undo history, plugins or search offsets. Existing header/tree rename state is reused instead of creating a second rename implementation.

For newly created notes, successful create/navigation immediately enters header rename with the whole stem selected. The user-requested 32-character safety cap is an InkVault policy, not an Obsidian compatibility claim. Header rename truncates by Unicode scalar count, shows a notice, then uses the existing save-first/collision-safe file operation. Existing rename behavior already refuses an occupied destination; the source note remains open and its dirty data is saved before the filesystem rename begins.

The current implementation keeps the virtual title in the editor column but outside source-space. A future visual-only refinement may make it scroll with the editor viewport; that must not move it into source offsets.

## 2. Current-file search from Spotlight

The repository already had two different search paths:

- Cmd/Ctrl+F: navigable find-in-file with active match state;
- global search/Spotlight: indexed FTS plus an active-note background highlight worker.

The requested Spotlight mode does not navigate. Therefore it reuses the existing revision/generation-guarded active-note highlight worker and adds a `CurrentFile` Spotlight scope whose result count is zero. `Tab` or `Enter` on **Search current file** enters this scope; typing updates yellow source-range highlights. Pressing Enter while in the scope has no target row and therefore cannot move the caret or editor scroll position.

This avoids a third search engine and preserves the foundation rule that background results must be validated against document/revision/query state before publication.

## 3. Sublime Text behavior used as an external-file reference

The current Sublime Text 4 development branch is Build 4207 (12 Aug 2026). Sublime documents `hot_exit` as application behavior, and its session/workspace model persists unsaved buffers separately from ordinary saved-file content. A current maintainer response in the public Sublime issue tracker specifically identifies unsaved buffer state with `Local/Session.sublime-session`; project/window state is workspace/session data rather than a rule that every external file must be copied beside its source. Build 4205 also explicitly notes restoration fixes for unsaved-file encoding, confirming that unsaved buffers remain a first-class restored state in current ST4.

Sources checked 2026-09-06:
- https://www.sublimetext.com/dev — current Build 4207 and Build 4205 changelog;
- https://www.sublimetext.com/blog/articles/sublime-text-4 — Sublime Text 4 / hot-exit improvements;
- https://www.sublimetext.com/docs/settings.html — application settings including `hot_exit`;
- https://www.sublimetext.com/docs/side_by_side.html — current Sublime Text 4 macOS data location under `~/Library/Application Support/Sublime Text`;
- https://github.com/sublimehq/sublime_text/issues/6339 — maintainer clarification that unsaved buffers are stored in `Local/Session.sublime-session` (behavioral corroboration, not architectural authority).

### InkVault decision

Opening an external text file must not turn its parent into a vault. ADR-0010 therefore introduces a managed system-data **Temporary files** workspace. We intentionally copy Sublime's *durable unsaved-buffer semantics*, not its exact monolithic session-file representation: InkVault stores user text as independent atomic Markdown mirrors so normal editor/search/index machinery keeps working and metadata writes cannot rewrite megabytes of unrelated buffer content. The hidden JSON remains a bounded relationship/state index.

Schema 2 separates identity from organization. Every mirror has a stable opaque `entry_id` and `<entry_id>.md` filename, while metadata records the mirror's current vault-relative path plus an optional external path/fingerprints. Mirrors may move through nested folders without changing external identity; reconcile rewrites paths and startup repairs stale paths by globally unique mirror filename. Duplicate repair candidates fail closed. The **Temporary files** workspace is intentionally selectable from the Vault chooser, but remains excluded from normal recent/last-vault state.

New notes in this workspace are unsourced durable mirrors. Debounced autosave writes the mirror automatically, its visible name is derived from the first non-empty content line, and Cmd+S opens the native Save dialog to attach the first external source. Cancelling that dialog cannot lose the mirror. First attachment refuses to overwrite an existing target. Once attached, outward write happens only on explicit Save and only after a current-original fingerprint check. A simple history removal is never allowed to delete an unsourced mirror because it may be the only durable copy.

App bootstrap acquires the managed vault lock before importing/updating shared cache state and scans/indexes only after import, so a concurrent second process cannot partially mutate the managed session before failing the single-writer gate. Background new-note creation returns only a new mirror entry and merges it into the live owner state; it never writes a stale cloned full-session snapshot that could roll back a simultaneous Save-As association.

This is intentionally stricter than treating the external file as an ordinary vault note. The original may be any extension, but the first safe slice accepts regular UTF-8 text only, rejects NUL/binary content and caps one file at 64 MiB before reading it into the editor lifecycle.

## 3.1. Editor-row geometry follow-up

Edit mode is treated as a source-oriented surface rather than typeset reading output. Heading/code/body textual rows therefore share one font size and one line height with no heading-specific vertical padding; heading weight/color still communicates structure. Reading mode alone retains the larger heading typography and presentation spacing. Physical source-line numbers are viewport chrome, not readable-column content: their gutter is pinned to the visible left edge of the editor surface and separated row-by-row with a thin horizontal rule.

## 4. Packaging and file associations

`cargo-packager` 0.11.8 supports explicit configuration selection and file associations. The previous `just package-macos` relied on config autodetection, which is the direct cause of the reported `Couldn't detect a valid configuration file` failure in environments where autodetection did not select `packager.json`.

Source checked 2026-09-06:
- https://docs.rs/cargo-packager/0.11.8/cargo_packager/
- https://github.com/crabnebula-dev/cargo-packager/releases/tag/cargo-packager-v0.11.8

Iteration 23 uses `cargo packager --config packager.json --release`, keeps `.app` + `.dmg` and adds portable archives for Linux/Windows/macOS. GitHub workflows are manual-only while this packaging surface is being validated.

GPUI 0.2.2 also exposes `Application::on_open_urls`, which is the platform hook needed for Finder/LaunchServices file-open events on macOS. Merely declaring an association would be unsafe here: the first external-file window owns a single managed-vault lock, so a repeated OS-open event must be routed into that live workspace rather than bootstrapping a second copy. Because this environment cannot compile or interaction-test that lifecycle, the **association was deferred** in Iteration 23 rather than registering a potentially broken default viewer.

### 4.1. Update (Iteration 51): the deferral is resolved

The two things this section named as missing now exist, so the association is registered (ADR-0044).

- **The platform callback is wired.** `App::on_open_urls` is registered on the `Application` value in `crates/app/src/main.rs`, before `run`. GPUI hands that callback no `App` and no window, and may invoke it from the platform thread, so it only converts the values to paths and deposits them in a process-global queue (`crates/app/src/platform/open_requests.rs`). Nothing else is allowed to happen there.
- **A repeated open is routed into the live workspace, so no second lock is taken.** `WorkspaceWindow::tick` drains the queue. When the running window already owns the managed external workspace it imports the file in place — the process already holds that vault's lock, so the refusal this section feared cannot happen. When the running window is a different vault, the request goes to the ordinary external-file entry point, which opens the managed workspace in its own window and still fails closed with the existing landing error if the lock is held.
- **Registration is per platform.** macOS gets `fileAssociations` in `packager.json`, which cargo-packager turns into `CFBundleDocumentTypes` (verified by running the packager and reading the emitted `Info.plist`). The Linux and Windows portable archives carry the payload the user runs once, because a portable archive has no package manager to do it.

What is **not** verified: installing an association on a real host and observing Finder hand a file to a running instance. This environment cannot run the GUI, so that remains a target-host smoke test.

The same published GPUI 0.2.2 API exposes `App::prompt_for_new_path(&Path, Option<&str>) -> Receiver<Result<Option<PathBuf>>>`, which is the native save-dialog seam used for first attachment of an unsourced mirror. Cancelling returns `None`, so the durable mirror can remain untouched rather than being converted into a failed/empty external save.

Source checked 2026-09-06:
- https://docs.rs/gpui/0.2.2/gpui/struct.App.html#method.prompt_for_new_path

## 5. Markdown Cleanup local/private URL policy

The cleanup exception is keyed to the current IANA special-purpose registries rather than only RFC1918. HTTP(S) links to localhost, `.localhost`/`.local`, RFC1918, loopback, link-local, shared/benchmark/documentation/reserved IPv4 space and selected non-globally-reachable IPv6 special-purpose ranges stay in prose and lose Markdown-link semantics; the destination is rendered as inline code. Globally reachable special-purpose exceptions are not swept into the local rule (for example `192.0.0.9`/`192.0.0.10`).

Sources checked 2026-09-06:
- https://www.iana.org/assignments/iana-ipv4-special-registry
- https://www.iana.org/assignments/iana-ipv6-special-registry
- https://www.iana.org/help/private-addresses

This classification is intentionally explicit because stable Rust still gates `IpAddr::is_global` behind the experimental `ip` feature; InkVault must remain on the pinned stable toolchain. Public HTTP(S) links retain the existing numbered appendix behavior.

## 6. Plugin Rust/WASI toolchain

The repository pins Rust 1.98.0 and the sample plugin targets `wasm32-wasip2`. The robust path is to make the active `rustup` authority explicit and fail before Cargo starts heavy dependency work. The preflight scripts therefore verify/install exactly:

- Rust toolchain `1.98.0`;
- target `wasm32-wasip2` on that toolchain;
- `rustup which cargo/rustc --toolchain 1.98.0` resolution;
- target exposure from the pinned rustc.

Build/test commands then use `rustup run 1.98.0 cargo ... --locked`. WIT bindings remain compiled by the plugin's existing `wit-bindgen` setup; `cargo-component` is not introduced as an accidental second toolchain requirement.

## 7. Deferred by evidence, not by placeholder

The external workspace core has a safe remove operation that refuses non-synchronized entries, but the requested Sublime-like **dot becomes X on hover** control is intentionally not wired in this artifact-only iteration because the environment has no Rust/GPUI toolchain for native compile/interaction verification. The status dots and safety semantics are implemented; the destructive hover affordance is the bounded follow-up after target-host verification.
