//! Windows executable resources: the application icon and the version block.
//!
//! Everything here is gated on the *target* OS, so a macOS build never writes a resource file and
//! the `.app` bundle keeps the icon cargo-packager reads from `packager.json`. The gate is on the
//! target rather than the host so that a macOS machine cross-compiling for Windows still gets a
//! proper executable, and so that this build script cannot become a second place where the macOS
//! bundle's appearance is decided.
//!
//! The `.rc` file is generated into `OUT_DIR` instead of being committed, because two of its values
//! come from Cargo (`CARGO_PKG_VERSION`, the crate name) and a committed copy would be a second
//! place to keep them in sync.

use std::{env, fmt::Write as _, fs, path::PathBuf};

/// Name shown by Explorer and by the `.md` association dialog.
const PRODUCT_NAME: &str = "InkVault";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/InkVault.ico");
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
    fs::write(&rc, resource_script(icon_line, major, minor, patch))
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
fn resource_script(icon_line: Option<String>, major: u32, minor: u32, patch: u32) -> String {
    let mut script = String::new();
    if let Some(icon_line) = icon_line {
        writeln!(script, "{icon_line}").expect("writing to a String cannot fail");
    }
    // The version block is what Explorer shows in the file properties and what `Get-Item` reports.
    // Leaving it out is the difference between "InkVault" and an empty description in the UI.
    writeln!(script, "1 VERSIONINFO").expect("writing to a String cannot fail");
    writeln!(script, "FILEVERSION {major},{minor},{patch},0")
        .expect("writing to a String cannot fail");
    writeln!(script, "PRODUCTVERSION {major},{minor},{patch},0")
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
        ("FileVersion", format!("{major}.{minor}.{patch}.0")),
        ("InternalName", "inkvault".to_owned()),
        ("OriginalFilename", "inkvault.exe".to_owned()),
        ("ProductName", PRODUCT_NAME.to_owned()),
        ("ProductVersion", format!("{major}.{minor}.{patch}.0")),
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
