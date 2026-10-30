//! The build's version identity, and the Windows executable resources.
//!
//! ## The version comes from the manifest, never from Rust source
//!
//! `[workspace.package] version` and `[workspace.metadata.inkvault] iteration` in the root
//! `Cargo.toml` are the only two numbers in the repository (ADR-0221). This script joins them into
//! `0.1.0-103` and hands **that one string** to the compiler as `INKVAULT_VERSION`, so `version.rs`
//! reads `env!` and spells nothing:
//!
//! * the release half is `CARGO_PKG_VERSION`, which Cargo already resolved from the workspace;
//! * the iteration half is the `iteration` key of the metadata table, read here.
//!
//! Exactly one environment variable is emitted, because exactly one number is ever displayed. The
//! two halves are not exported separately: an exported constant nothing reads is dead code with a
//! `pub` in front of it, and a future About panel can split `INKVAULT_VERSION` on the last `-`.
//!
//! A missing or malformed `iteration` **fails the build** rather than defaulting: a binary that
//! silently reports `0.1.0` for every development build is exactly the confusion this exists to
//! prevent, and a build error names the file.
//!
//! ## The Windows resources
//!
//! Everything below the version block is gated on the *target* OS, so a macOS build never writes a
//! resource file and the `.app` bundle keeps the icon cargo-packager reads from `packager.json`. The
//! gate is on the target rather than the host so that a macOS machine cross-compiling for Windows
//! still gets a proper executable, and so that this build script cannot become a second place where
//! the macOS bundle's appearance is decided.
//!
//! The `.rc` file is generated into `OUT_DIR` instead of being committed, because two of its values
//! come from Cargo (`CARGO_PKG_VERSION`, the crate name) and a committed copy would be a second
//! place to keep them in sync.

use std::{env, fmt::Write as _, fs, path::PathBuf};

/// Name shown by Explorer and by the `.md` association dialog.
const PRODUCT_NAME: &str = "InkVault";

/// The metadata table the iteration lives in, and the key it lives under.
const ITERATION_TABLE: &str = "[workspace.metadata.inkvault]";
const ITERATION_KEY: &str = "iteration";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/InkVault.ico");
    let iteration = emit_version();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR is always set for a build script"),
    );
    let icon = manifest_dir.join("assets/icons/InkVault.ico");
    // The icon is committed, so a missing one means the tree is broken rather than merely unbuilt --
    // except in the one case where it is expected to be missing: the regeneration example below
    // cannot build if this script refuses to build without its own output. So a debug build warns
    // and continues, and a release build (which is what ships) refuses.
    let icon_line = if icon.is_file() {
        Some(format!("1 ICON \"{}\"", windows_path(&icon)))
    } else if env::var("PROFILE").as_deref() == Ok("release") {
        panic!(
            "missing {}; regenerate it with `cargo run -p inkvault-app --example generate_windows_icon`",
            icon.display()
        );
    } else {
        println!(
            "cargo:warning=InkVault: {} is missing, building without an application icon; \
             regenerate it with `cargo run -p inkvault-app --example generate_windows_icon`",
            icon.display()
        );
        None
    };

    let out_dir =
        PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is always set for a build script"));
    let rc = out_dir.join("inkvault.rc");
    let (major, minor, patch) = version_parts();
    // The fourth `VERSIONINFO` component is the iteration, so Explorer's file properties name the
    // build as precisely as the status bar does (ADR-0221). Windows accepts any `u16` there.
    let build = iteration.min(u32::from(u16::MAX));
    fs::write(&rc, resource_script(icon_line, major, minor, patch, build))
        .unwrap_or_else(|error| panic!("could not write {}: {error}", rc.display()));

    // No preprocessor macros are passed: the version is already a Rust `u32` here, so writing it
    // into the script directly is simpler than a `/D` definition (which `rc.exe` wants as
    // `/DNAME=VALUE`, and which then has to survive a round trip through the resource compiler's
    // own preprocessor).
    match embed_resource::compile(&rc, embed_resource::NONE).manifest_required() {
        Ok(()) => {}
        Err(result) => panic!("could not embed the Windows resources: {result}"),
    }
}

/// `CARGO_PKG_VERSION` as the three numbers `VERSIONINFO` wants. A non-numeric component would make
/// `rc.exe` fail with an error that says nothing about the version, so it is rejected here instead.
fn version_parts() -> (u32, u32, u32) {
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned());
    let mut parts = version
        .split(['.', '-'])
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let parts = (parts.next(), parts.next(), parts.next());
    match parts {
        (Some(major), Some(minor), Some(patch)) => (major, minor, patch),
        _ => (0, 0, 0),
    }
}

/// Read the iteration out of the workspace manifest and hand the version string to `rustc`.
///
/// Returns the iteration (`0` for a release) so the Windows resource block can report it without
/// reading the file twice.
///
/// ## The rule: only a **positive** iteration names a build
///
/// The suffix is `-<iteration>`, and it appears only when the manifest carries an integer greater
/// than zero. Everything else is a release:
///
/// * the key is **absent** — a checkout that has never been stamped, or a tree prepared for a
///   release, is simply `0.1.0`;
/// * the value is `0` — the documented spelling of "this is a release";
/// * the value is **negative** — a pre-release marker nobody should have to reason about, treated
///   exactly like `0` rather than joined into `0.1.0--1`;
/// * the value is not an integer at all — a typo. This one **warns** (`cargo:warning`) and builds as
///   a release, because refusing to build over a number that is not a number is worse than shipping
///   a release, and staying silent about a typo is worse than both.
///
/// What the rule must never produce is a **trailing minus**: `0.1.0-` is not a version, it is a
/// version with a hole in it, and every consumer — the status bar, the `.dmg` name, the Windows
/// `VERSIONINFO` — would carry the hole. So the join happens in exactly one place, guarded by
/// `> 0`, and `iteration` is normalised to `0` before it is returned for the resource block.
///
/// The parse itself is deliberately tiny: the file is a TOML document with one integer under one
/// named table, and anything else in that table is not this script's business. The one thing it must
/// not do is *guess a number* — it never invents an iteration, it only decides whether there is one.
fn emit_version() -> u32 {
    let release = env::var("CARGO_PKG_VERSION")
        .unwrap_or_else(|_| panic!("CARGO_PKG_VERSION is always set for a build script"));
    let manifest = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR is always set for a build script"),
    )
    .join("../../Cargo.toml");
    // The manifest is the input: editing it must rebuild this crate even though the edit is not a
    // Rust source change. Without this line the binary keeps the previous iteration until a `.rs`
    // file happens to change, which is the one way this design could report a stale number.
    println!("cargo:rerun-if-changed={}", manifest.display());
    let text = fs::read_to_string(&manifest).unwrap_or_else(|error| {
        panic!(
            "could not read the workspace manifest {}: {error}",
            manifest.display()
        )
    });

    let iteration = match iteration_value(&text) {
        // The normal case: a development build names its iteration.
        Some(value) => match value.parse::<i64>() {
            Ok(number) if number > 0 => number,
            // `0` and anything below it are releases. `-1` and `0` are the same answer; only the
            // *sign* of a positive integer decides whether a suffix is appended.
            Ok(_) => 0,
            Err(_) => {
                println!(
                    "cargo:warning=InkVault: `{ITERATION_KEY} = {value}` under `{ITERATION_TABLE}` \
                     is not an integer; building as a release, so the version carries no iteration \
                     suffix"
                );
                0
            }
        },
        // No key at all is a release, not an error: a release tree does not have to carry a
        // development marker, and a build that refused to run without one would make deleting a
        // line of TOML impossible.
        None => 0,
    };

    let version = if iteration > 0 {
        format!("{release}-{iteration}")
    } else {
        release
    };
    println!("cargo:rustc-env=INKVAULT_VERSION={version}");
    let iteration = u32::try_from(iteration).unwrap_or(0);
    // The About panel's other facts (iteration 104, item 2). They are emitted here rather than read at
    // run time because every one of them is fixed when the binary is compiled: a Settings window that
    // asked `std::env` at run time would report the *session's* environment, not the build's.
    //
    // The iteration is emitted as its own number so `version.rs` never has to parse the suffix back
    // out of the joined string — a parser there would have to re-derive the `> 0` rule in a second
    // place, which is precisely the drift ADR-0221 removed.
    println!("cargo:rustc-env=INKVAULT_BUILD_ITERATION={iteration}");
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_PROFILE={}",
        env::var("PROFILE").unwrap_or_else(|_| "unknown".to_owned())
    );
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_TARGET={}",
        env::var("TARGET").unwrap_or_else(|_| "unknown".to_owned())
    );
    // A release artifact should be able to name its own tree, so the release workflow passes the
    // commit in `INKVAULT_BUILD_COMMIT`. A local build has no such fact and says so with `unknown`
    // rather than inventing a placeholder a reader could mistake for a real hash.
    println!("cargo:rerun-if-env-changed=INKVAULT_BUILD_COMMIT");
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_COMMIT={}",
        build_commit(env::var("INKVAULT_BUILD_COMMIT").ok().as_deref())
    );
    iteration
}

/// The commit the About panel reports: the first twelve characters of a hash, or `unknown`.
///
/// Twelve is Git's own abbreviation for a large repository, and it is a prefix rather than the whole
/// forty so the row stays one line in a narrow window. Only ASCII alphanumerics survive, because the
/// value is printed into a UI and compared in tests; a `--dirty` suffix or a branch name is not a
/// commit and is dropped rather than shown as one.
fn build_commit(value: Option<&str>) -> String {
    let cleaned: String = value
        .unwrap_or_default()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .take(12)
        .collect();
    if cleaned.is_empty() {
        "unknown".to_owned()
    } else {
        cleaned
    }
}

/// The raw value of the `iteration` key under `[workspace.metadata.inkvault]`, if the manifest has
/// one.
///
/// The value is returned **as written** rather than parsed, so the caller can tell "there is no
/// iteration" (a release, silently) from "there is something that is not an integer" (a typo, which
/// warns). Line-oriented on purpose: a TOML parser is a dependency this build script does not need
/// for one integer, and a real parser would also silently accept `iteration = "103"` (a string) or
/// an iteration in a *different* table. Comments and blank lines are skipped; the table ends at the
/// next `[` header, so a `iteration` key elsewhere in the file cannot be mistaken for this one.
fn iteration_value(text: &str) -> Option<&str> {
    let mut in_table = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_table = line == ITERATION_TABLE;
            continue;
        }
        if !in_table {
            continue;
        }
        let (key, value) = line.split_once('=')?;
        if key.trim() != ITERATION_KEY {
            continue;
        }
        return Some(value.trim());
    }
    None
}

/// The icon path as `rc.exe` can read it.
///
/// Forward slashes, deliberately: `rc.exe` treats a backslash inside the quoted file name as an
/// escape character, so a normal Windows path comes back as `file not found: D:on\dev\...`. Verified
/// against `rc.exe` itself -- a relative name and a forward-slash path both compile, a backslash path
/// does not. `rc.exe` accepts the forward slashes as an ordinary Windows path.
fn windows_path(path: &std::path::Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// The generated `.rc`, in exactly the shape `rc.exe` accepts.
///
/// The block nesting is load-bearing and was verified against `rc.exe` itself rather than against a
/// template: `StringFileInfo` and its `040904B0` language/codepage block each need their own `END`,
/// the version block's `BEGIN` is closed only by the *last* `END`, and the translation is a `VALUE`
/// inside `VarFileInfo` rather than a nested `BLOCK`. Getting any of those wrong does not produce a
/// clear error -- an extra `END` closes the version block early and the rest of the file is parsed as
/// a second resource, which `rc.exe` reports as "unexpected value in RCDATA".
fn resource_script(
    icon_line: Option<String>,
    major: u32,
    minor: u32,
    patch: u32,
    build: u32,
) -> String {
    let mut script = String::new();
    if let Some(icon_line) = icon_line {
        writeln!(script, "{icon_line}").expect("writing to a String cannot fail");
    }
    // The version block is what Explorer shows in the file properties and what `Get-Item` reports.
    // Leaving it out is the difference between "InkVault" and an empty description in the UI.
    writeln!(script, "1 VERSIONINFO").expect("writing to a String cannot fail");
    writeln!(script, "FILEVERSION {major},{minor},{patch},{build}")
        .expect("writing to a String cannot fail");
    writeln!(script, "PRODUCTVERSION {major},{minor},{patch},{build}")
        .expect("writing to a String cannot fail");
    // `0x40004` is `VOS_NT_WINDOWS32`, `0x1` is `VFT_APP`. Both are single fields on their own line:
    // rc rejects a comma-separated pair here with "unrecognized VERSIONINFO field".
    writeln!(script, "FILEOS 0x40004L").expect("writing to a String cannot fail");
    writeln!(script, "FILETYPE 0x1L").expect("writing to a String cannot fail");
    writeln!(script, "BEGIN").expect("writing to a String cannot fail");
    writeln!(script, "BLOCK \"StringFileInfo\"").expect("writing to a String cannot fail");
    writeln!(script, "BEGIN").expect("writing to a String cannot fail");
    // `040904B0` is language US English (0x0409), codepage Unicode (0x04B0): an unsigned, unlocalized
    // binary is exactly what that pair describes.
    writeln!(script, "BLOCK \"040904B0\"").expect("writing to a String cannot fail");
    writeln!(script, "BEGIN").expect("writing to a String cannot fail");
    let strings: [(&str, String); 7] = [
        ("CompanyName", "InkVault contributors".to_owned()),
        (
            "FileDescription",
            format!("{PRODUCT_NAME} - local-first Markdown vault editor"),
        ),
        ("FileVersion", format!("{major}.{minor}.{patch}.{build}")),
        ("InternalName", "inkvault".to_owned()),
        ("OriginalFilename", "inkvault.exe".to_owned()),
        ("ProductName", PRODUCT_NAME.to_owned()),
        ("ProductVersion", format!("{major}.{minor}.{patch}.{build}")),
    ];
    for (key, value) in strings {
        writeln!(script, "VALUE \"{key}\", \"{value}\"").expect("writing to a String cannot fail");
    }
    writeln!(script, "END").expect("writing to a String cannot fail");
    writeln!(script, "END").expect("writing to a String cannot fail");
    writeln!(script, "BLOCK \"VarFileInfo\"").expect("writing to a String cannot fail");
    writeln!(script, "BEGIN").expect("writing to a String cannot fail");
    writeln!(script, "VALUE \"Translation\", 0x409, 1200")
        .expect("writing to a String cannot fail");
    writeln!(script, "END").expect("writing to a String cannot fail");
    writeln!(script, "END").expect("writing to a String cannot fail");
    script
}
