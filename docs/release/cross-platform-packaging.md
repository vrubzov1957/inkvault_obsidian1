# Cross-platform packaging and portable install

Iteration 23 keeps release automation **manual-only** while the packaging matrix is being validated.

## Local package recipes

All Rust commands use the committed lockfile.

```bash
# Current host
just package-current

# macOS host: .app + .dmg + portable .zip + hand-off folder
just package-macos
just dmg-macos     # disk image only
just app-macos     # application bundle only
just verify-macos  # re-verify and restage what is already in target/packages

# Linux host: portable .tar.gz
just package-linux

# Windows host (Git Bash / just): portable .zip
just package-windows
```

## macOS packaging

`just package-macos` runs `scripts/package_macos.sh`, which drives Cargo Packager with the
committed `packager.json` and then signs, verifies, checksums and stages the result.

1. `scripts/packager_config.py` resolves the configuration, folding the environment into
   `packager.json`, and passes the result to `cargo packager --config <json string>`. Passing
   a JSON string rather than a file path matters twice over: it is the only way to set the
   signing identity, because Cargo Packager 0.11.x reads `macos.signingIdentity` from the
   configuration and never from the environment; and it keeps the working directory at the
   repository root, so every repository-relative path keeps resolving.
2. `cargo packager` builds the release binary, the `.app` bundle and the `.dmg`, signing the
   bundle *before* it is embedded into the disk image. Signing after the fact would leave an
   unsigned copy inside the DMG, which is what the recipient actually opens.
3. The script verifies the signature, the disk image checksum, the Gatekeeper assessment and
   the notarization tickets, writes `.sha256` sidecars next to the artifacts and copies
   everything into `target/dist/macos-<arch>/`.

The `name` field in `packager.json` is required. Without it Cargo Packager 0.11.x tries to
derive the app name by changing into the config file and fails with
`I/O Error (…/packager.json): Not a directory (os error 20)`, which says nothing about the
real cause.

Signing is opt-in and driven entirely by the environment:

| Environment | Result |
| --- | --- |
| *(nothing set)* | ad-hoc signed bundle and ad-hoc signed DMG, no notarization |
| `INKVAULT_SIGNING_IDENTITY` or `APPLE_SIGNING_IDENTITY` | Developer ID signed, hardened runtime, entitlements from `crates/app/assets/entitlements.plist` |
| …plus `APPLE_KEYCHAIN_PROFILE`, or `APPLE_ID` + `APPLE_PASSWORD` + `APPLE_TEAM_ID` | additionally notarized and stapled — the bundle by Cargo Packager, the DMG by the script, which Cargo Packager leaves unnotarized |
| `INKVAULT_REQUIRE_NOTARIZATION=1` | fail unless the result is a stapled Developer ID build |

Ad-hoc signing is not a substitute for notarization: Gatekeeper still refuses the first
launch, and the generated `INSTALL.txt` documents the one-time "Open" step for the recipient.

## Hand-off folder

`just package-macos` leaves a folder that can be sent as-is, under
`target/dist/macos-<arch>/`:

- `InkVault-<version>-macos-<arch>.dmg` and `.dmg.sha256`
- `InkVault-<version>-macos-<arch>.zip` and `.zip.sha256`
- `THIRD_PARTY_NOTICES.html`, when `just licenses` has been run
- `INSTALL.txt` — install steps, the Gatekeeper step for a non-notarized build, and the
  checksum commands

The checksum sidecars in the hand-off folder are recomputed for the renamed files, so
`shasum -a 256 -c <name>.sha256` works there directly.

## Manual GitHub workflows

- **Pull-request CI** — policy, locked workspace tests/clippy/release builds on macOS, Windows and Linux, plus standalone plugin SDK/sample WASIp2 checks.
- **Manual audit and benchmarks** — policy checks and bounded benchmark fixtures.
- **Manual cross-platform packages** — native-runner portable packages on Linux, Windows and macOS; the macOS job runs `scripts/package_macos.sh`, so it also ad-hoc signs and verifies the `.app` and `.dmg` and uploads the hand-off folder. Architecture follows the selected GitHub runner.
- **Release macOS** — Developer ID signing and notarization through the same script with `INKVAULT_REQUIRE_NOTARIZATION=1`, still invoked manually.

Packaging, audit and release workflows remain manual-only. Normal `.github/workflows/ci.yml` runs on pull requests; release/package workflows have no push, tag or schedule trigger.

## Portable release asset names

The manual package workflow emits stable latest-release names so the installer can select by OS and architecture:

- `InkVault-linux-x86_64.tar.gz`
- `InkVault-linux-arm64.tar.gz`
- `InkVault-windows-x86_64.zip`
- `InkVault-windows-arm64.zip`
- `InkVault-macos-x86_64.zip`
- `InkVault-macos-arm64.zip`
- `InkVault_<version>_<arch>.dmg`, the Cargo Packager name in `target/packages/`, and
  `InkVault-<version>-macos-<arch>.dmg`, the same image under its hand-off name
- a sibling `.sha256` for every portable archive and DMG

## One-line portable install from GitHub Releases

The supplied source archive has no `.git` metadata, so it does not contain an authoritative GitHub `owner/repository` slug. Replace both placeholders with the real repository and branch after publishing.

Linux/macOS (installs into `./InkVault` by default):

```bash
curl -fsSL https://raw.githubusercontent.com/<owner>/<repo>/<branch>/scripts/install-portable.sh | INKVAULT_REPOSITORY=<owner>/<repo> bash
```

Windows PowerShell (installs into `.\InkVault` by default):

```powershell
$env:INKVAULT_REPOSITORY='<owner>/<repo>'; irm https://raw.githubusercontent.com/<owner>/<repo>/<branch>/scripts/install-portable.ps1 | iex
```

Both installers:

1. detect supported architecture;
2. download only the matching asset from the latest release by default;
3. download its `.sha256` sidecar;
4. verify SHA-256 before extraction;
5. extract a portable `InkVault` directory into the requested/current directory.

Set `INKVAULT_INSTALL_DIR` to change the destination or `INKVAULT_RELEASE_TAG` to pin a release. The Unix script also accepts `--repo`, `--dir` and `--tag` when invoked from disk.

## Markdown file association

Iteration 23 deliberately does **not** register `.md` / `.markdown` as a system association yet. Direct executable file arguments already route regular text files through ADR-0010's managed external-file workspace instead of treating their parent folder as a vault.

For GPUI 0.2.2, macOS Finder/LaunchServices file opens are delivered through `Application::on_open_urls`, not merely command-line arguments. A robust association therefore also needs routing of repeated OS-open events into the already-open managed external workspace without acquiring a second vault lock. That lifecycle cannot be interaction-tested in this artifact environment, so publishing a system association now would violate the fail-closed requirement. Enable the packaging association only after the target-host callback/lock smoke test is implemented and passes.
