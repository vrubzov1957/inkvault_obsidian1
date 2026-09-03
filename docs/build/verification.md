# Local verification

Run from repository root:

```bash
just bootstrap
just check
just build-release
```

For interactive validation on macOS 15+:

1. `just dev` and choose a temporary vault.
2. Confirm `.inkvault/vault.json` appears but `.inkvault` does not appear in the tree.
3. Create/open a Markdown note, type Cyrillic/Japanese/emoji text, wait >500 ms and verify disk bytes.
4. Modify the same file externally while the in-memory buffer is dirty and confirm a persistent conflict banner appears before any overwrite.
5. Use Cmd+P for Quick Open and Cmd+Shift+F for body search while indexing is active.
6. Move/rename/create/delete files externally and confirm tree reconciliation.
7. `just package-macos`, install the DMG on a clean test account, and repeat basic open/edit/search smoke.
