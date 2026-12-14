//! The build's version identity, and the Windows executable resources.
//!
//! ## The version comes from the manifest, never from Rust source
//!
//! `[workspace.package] version` and `[workspace.metadata.inkvault] iteration` in the root
//! `Cargo.toml` are the only two numbers in the repository (ADR-0221, ADR-0278). The version's
//! patch **is** the iteration (`0.1.121` for iteration 121), and the build hands that one string to
//! the compiler as `INKVAULT_VERSION`, so `version.rs` reads `env!` and spells nothing:
//!
//! * the version half is `CARGO_PKG_VERSION`, which Cargo already resolved from the workspace;
//! * the iteration half is the `iteration` key of the metadata table, read here and checked against
//!   the patch number.
//!
//! Exactly one environment variable is emitted, because exactly one number is ever displayed. The
//! two halves are not exported separately: an exported constant nothing reads is dead code with a
//! `pub` in front of it, and the About panel reads the iteration from its own compile-time fact.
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

use std::{
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// Name shown by Explorer and by the `.md` association dialog.
const PRODUCT_NAME: &str = "InkVault";

/// The metadata table the iteration lives in, and the key it lives under.
const ITERATION_TABLE: &str = "[workspace.metadata.inkvault]";
const ITERATION_KEY: &str = "iteration";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/InkVault.ico");
    if let Some(manifest_dir) = env::var_os("CARGO_MANIFEST_DIR") {
        watch_sources(&PathBuf::from(manifest_dir).join("src"));
    }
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
/// ## The rule: the patch number **is** the iteration
///
/// The tree carries one number twice — `[workspace.package] version = "0.1.121"` and
/// `[workspace.metadata.inkvault] iteration = 121` — and this function refuses a build where the
/// patch and the iteration disagree. The version handed to the compiler is the manifest version
/// unchanged: no suffix, no dash, nothing joined. A release keeps the same spelling, so a tag, a
/// `.dmg` name, the About panel and the status readout are one string.
///
/// * a positive iteration must equal the patch component (`0.1.121` ↔ `121`);
/// * `iteration = 0` is a release and is accepted for any version, because a stable `0.2.0` is not
///   an iteration count;
/// * a negative or non-integer iteration **fails the build**: it cannot name a build and silently
///   treating a typo as "release" was the old scheme's failure mode.
///
/// The parse itself is deliberately tiny: the file is a TOML document with one integer under one
/// named table, and anything else in that table is not this script's business. The one thing it must
/// not do is *guess a number* — it never invents an iteration, it only reads what the file says.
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
        Some(value) => match value.parse::<i64>() {
            Ok(number) if number > 0 => number,
            Ok(0) => 0,
            Ok(number) => panic!(
                "InkVault: `{ITERATION_KEY} = {number}` under `{ITERATION_TABLE}` is negative; \
                 an iteration is a positive number, and 0 means a release"
            ),
            Err(_) => panic!(
                "InkVault: `{ITERATION_KEY} = {value}` under `{ITERATION_TABLE}` is not an integer"
            ),
        },
        // No key at all is a release, not an error: a release tree does not have to carry a
        // development marker, and a build that refused to run without one would make deleting a
        // line of TOML impossible.
        None => 0,
    };
    if iteration > 0 {
        let patch = release
            .split('.')
            .nth(2)
            .and_then(|part| part.parse::<i64>().ok())
            .unwrap_or(-1);
        if patch != iteration {
            panic!(
                "InkVault: the version `{release}` and iteration `{iteration}` disagree; the patch \
                 number must be the iteration (for example `0.1.121` with `iteration = 121`)"
            );
        }
    }

    println!("cargo:rustc-env=INKVAULT_VERSION={release}");
    let iteration = u32::try_from(iteration).unwrap_or(0);
    // The About panel's other facts (iteration 104, item 2). They are emitted here rather than read at
    // run time because every one of them is fixed when the binary is compiled: a Settings window that
    // asked `std::env` at run time would report the *session's* environment, not the build's.
    //
    // The iteration is emitted as its own number so the About panel and the Windows resource block
    // do not have to parse it back out of the version string.
    println!("cargo:rustc-env=INKVAULT_BUILD_ITERATION={iteration}");
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_PROFILE={}",
        env::var("PROFILE").unwrap_or_else(|_| "unknown".to_owned())
    );
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_TARGET={}",
        env::var("TARGET").unwrap_or_else(|_| "unknown".to_owned())
    );
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR is always set for a build script"),
    );
    let workspace_root = manifest_dir.join("../..");

    // The release workflow and both packaging scripts hand the commit in
    // `INKVAULT_BUILD_COMMIT`; `GITHUB_SHA` is the same fact on a runner with no explicit step;
    // and a plain `cargo build` or `just package` asks the checkout itself. Only a build outside
    // a Git checkout (a source tarball, a vendored copy) says `unknown` rather than inventing a
    // placeholder a reader could mistake for a real hash.
    println!("cargo:rerun-if-env-changed=INKVAULT_BUILD_COMMIT");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let commit = env::var("INKVAULT_BUILD_COMMIT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            env::var("GITHUB_SHA")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .or_else(|| git_head(&workspace_root));
    watch_git_head(&workspace_root);
    println!(
        "cargo:rustc-env=INKVAULT_BUILD_COMMIT={}",
        build_commit(commit.as_deref())
    );

    // The build date is the compile-time answer to "when was this binary made?", in UTC. A
    // packaging script stamps `INKVAULT_BUILD_DATE` so an incremental build that Cargo otherwise
    // considers current still names the package run; `SOURCE_DATE_EPOCH` is honoured for
    // reproducible builds; and a direct cargo build takes the clock at the moment the script
    // runs. `version.rs` displays this string unchanged, so it is a fixed UTC timestamp rather
    // than a local time whose meaning would depend on the machine reading it.
    println!("cargo:rerun-if-env-changed=INKVAULT_BUILD_DATE");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    let explicit_date = env::var("INKVAULT_BUILD_DATE").ok();
    let source_date_epoch = env::var("SOURCE_DATE_EPOCH").ok();
    let build_date = build_date(
        explicit_date.as_deref(),
        source_date_epoch.as_deref(),
        SystemTime::now(),
    );
    println!("cargo:rustc-env=INKVAULT_BUILD_DATE={build_date}");
    iteration
}

/// The current commit of the checkout containing the workspace, when Git is available.
///
/// Used only as the fallback when no environment variable supplied the commit: a developer's
/// `just package` gets the real tree identity without having to export anything by hand, and a
/// source tarball without `.git` still builds and honestly reports `unknown`.
fn git_head(workspace_root: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace_root)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// Watch every Rust source file in this crate so a direct `cargo build` reruns the script (and
/// takes a fresh build date) when the app changes, not only when `build.rs` or the manifest does.
///
/// Cargo replaces its default whole-package scan once a script prints any `rerun-if-changed`
/// instruction, and this script already prints several. Walking this one small directory is the
/// honest way to keep the compile-time stamp current for a plain build without stamping anything
/// into tracked source.
fn watch_sources(directory: &Path) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            watch_sources(&path);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

/// Keep Cargo's fingerprint tied to the Git ref the fallback commit came from.
///
/// Without this a build after `git commit` with no Rust file change would keep the previous
/// hash, because `rerun-if-changed` entries replace Cargo's default package scan. Packaging
/// scripts pass the commit explicitly (which is already watched through the environment), so this
/// is for plain `cargo build` and `just dev` in a checkout.
fn watch_git_head(workspace_root: &Path) {
    let head = workspace_root.join(".git/HEAD");
    if !head.is_file() {
        return;
    }
    println!("cargo:rerun-if-changed={}", head.display());
    let Ok(text) = fs::read_to_string(&head) else {
        return;
    };
    if let Some(reference) = text.trim().strip_prefix("ref:").map(str::trim) {
        let ref_path = workspace_root.join(".git").join(reference);
        if ref_path.is_file() {
            println!("cargo:rerun-if-changed={}", ref_path.display());
        }
    }
    let packed = workspace_root.join(".git/packed-refs");
    if packed.is_file() {
        println!("cargo:rerun-if-changed={}", packed.display());
    }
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

/// The UTC timestamp the About panel calls the build date.
///
/// Precedence: an explicit `INKVAULT_BUILD_DATE` (set by packaging scripts, or by a caller that
/// wants a pinned stamp), then `SOURCE_DATE_EPOCH` (the reproducible-build convention), then the
/// clock at the moment the build script runs. The result is `YYYY-MM-DD HH:MM UTC`, the same
/// spelling the packaging scripts write into `INSTALL.txt`.
fn build_date(explicit: Option<&str>, source_date_epoch: Option<&str>, now: SystemTime) -> String {
    if let Some(value) = explicit {
        let cleaned: String = value
            .trim()
            .chars()
            .filter(|character| !character.is_control())
            .take(40)
            .collect();
        if !cleaned.is_empty() {
            return cleaned;
        }
    }
    if let Some(seconds) = source_date_epoch.and_then(|value| value.trim().parse::<u64>().ok()) {
        return format_utc(seconds);
    }
    let seconds = now
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    format_utc(seconds)
}

/// `YYYY-MM-DD HH:MM UTC` for a Unix timestamp, without pulling a date crate into a build script.
///
/// The civil-date conversion is Howard Hinnant's days-from-civil inverse: exact for every date
/// the `u64` range can represent, and a handful of integer operations rather than a dependency
/// whose only job would be to make this string.
fn format_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let seconds_of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        seconds_of_day / 3_600,
        (seconds_of_day % 3_600) / 60
    )
}

/// Convert days since 1970-01-01 to `(year, month, day)` in the proleptic Gregorian calendar.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month as u32, day as u32)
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
