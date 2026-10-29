//! The one place this build's version is *read* — never written (iteration 103, ADR-0221).
//!
//! ## Why no number appears in this file
//!
//! The version is configuration, not source. `Cargo.toml` holds the two numbers the whole repository
//! agrees on — the release under `[workspace.package]` and the iteration under
//! `[workspace.metadata.inkvault]`, spelled here as placeholders because a doc comment that carried
//! the real digits would be one more copy for a guard to chase:
//!
//! ```toml
//! [workspace.package]
//! version = "<release>"
//!
//! [workspace.metadata.inkvault]
//! iteration = <iteration>
//! ```
//!
//! `crates/app/build.rs` reads them, joins them into `<release>-<iteration>` and passes the result to
//! the compiler as [`VERSION`]. This module only re-exports what the build decided, so bumping an
//! iteration is one line of TOML — for the binary, for the package recipes and for the scripts,
//! which read the same table through `scripts/project_version.py`.
//!
//! A literal here would be a second source of truth that no tool can see: the binary would report one
//! number and the `.dmg` in `dist/` another, and neither would be wrong on its own.
//!
//! ## One constant, not three
//!
//! The build joins the two halves before it hands them over, and this module exposes the joined
//! string alone. A separate `RELEASE` and `ITERATION` were exported at first and were dead code the
//! moment the status bar started showing the whole version: nothing read them outside tests, which is
//! precisely what `dead_code` reports on a binary crate. The halves are still recoverable — split on
//! the last `-` — and the invariant that matters (the binary's number equals the manifest's) is
//! pinned by the tests below rather than by a constant compared with itself.
//!
//! ## What "no iteration" means
//!
//! Only a **positive** `iteration` names a build. `0`, a negative number and an absent key are all
//! the same answer: this is a release, the suffix is dropped, and the binary reports the release
//! alone. The rule lives in `build.rs`, next to the number, so this module has no branch at all —
//! which is also why nothing here can produce a version with a trailing separator: the join is
//! guarded by `> 0` in the one place that performs it.

/// The version a human reads: `<release>-<iteration>`, or the release alone when the manifest names
/// no positive iteration.
pub const VERSION: &str = env!("INKVAULT_VERSION");

/// [`VERSION`], as a function, for the call sites that ask for "the version".
///
/// Kept as a function rather than exposing the constant alone so that a caller cannot accidentally
/// format a second spelling of it: there is one answer and it is this one.
#[must_use]
pub fn version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The workspace manifest, compiled in so the test can compare the binary with its own config.
    const MANIFEST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml"));

    /// The `iteration` of `[workspace.metadata.inkvault]`, parsed with the same rules `build.rs` uses.
    ///
    /// Deliberately a second parser: `build.rs` and this test are in different compilation units, and
    /// the point of the test is to check that the value the *build* saw is the value the *file* holds.
    /// If the two ever disagree, the binary and the manifest have drifted and this fails.
    ///
    /// `None` means "no integer here", which is the release case: an absent key and a value that is
    /// not a number are the same answer to the build, and the tests below treat both as `0`.
    fn manifest_iteration() -> Option<i64> {
        let mut in_table = false;
        for line in MANIFEST.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                in_table = line == "[workspace.metadata.inkvault]";
                continue;
            }
            if !in_table {
                continue;
            }
            let (key, value) = line.split_once('=')?;
            if key.trim() != "iteration" {
                continue;
            }
            return value.trim().parse::<i64>().ok();
        }
        None
    }

    /// The iteration as the build normalises it: a positive integer, or `0` for "this is a release".
    fn normalised_iteration() -> i64 {
        manifest_iteration().filter(|value| *value > 0).unwrap_or(0)
    }

    /// The invariant the whole design exists for: the number the binary reports is the number the
    /// manifest declares, re-derived here from `CARGO_PKG_VERSION` and the manifest's `iteration`.
    ///
    /// The re-derivation is the point. Comparing `VERSION` with an exported `RELEASE` and `ITERATION`
    /// would only prove the build is self-consistent; deriving it from the *file* is what catches a
    /// `build.rs` that stopped reading the table, a manifest edit the build never saw, and an
    /// iteration that was typed into a Rust constant by mistake.
    #[test]
    fn the_version_is_the_manifest_release_and_iteration_joined() {
        let iteration = normalised_iteration();
        let release = env!("CARGO_PKG_VERSION");
        let expected = if iteration > 0 {
            format!("{release}-{iteration}")
        } else {
            release.to_owned()
        };
        assert_eq!(VERSION, expected, "the binary and the manifest disagree");
        assert_eq!(version(), VERSION);
        assert!(
            release.split('.').count() >= 3,
            "the release is not a three-part version: {release}"
        );
    }

    /// Only a **positive** iteration names a build, and nothing else may leave a mark on the string.
    ///
    /// This is the rule that could silently invert in either direction — a `-0` suffix in the status
    /// bar is a suffix nobody wants, and a missing suffix on an iteration build is the confusion the
    /// suffix exists to remove — so both directions are asserted, and so is the shape of the join:
    /// no doubled separator, no trailing `-`, exactly one `-` when there is an iteration.
    #[test]
    fn the_iteration_suffix_appears_only_for_a_positive_iteration() {
        let release = env!("CARGO_PKG_VERSION");
        let iteration = normalised_iteration();
        if iteration > 0 {
            assert!(
                VERSION.ends_with(&format!("-{iteration}")),
                "a development build must end with its iteration: {VERSION}"
            );
            assert!(
                VERSION.starts_with(&format!("{release}-")),
                "the release half must survive the join: {VERSION}"
            );
            assert_eq!(
                VERSION.matches('-').count(),
                1,
                "the join must add exactly one separator: {VERSION}"
            );
        } else {
            assert_eq!(VERSION, release);
            assert!(
                !VERSION.contains('-'),
                "a release must not carry an iteration suffix: {VERSION}"
            );
        }
        assert!(
            !VERSION.ends_with('-'),
            "a trailing separator is a version with a hole in it: {VERSION}"
        );
    }

    /// The one duplicate that cannot be removed has to stay honest. `packager.json` is what the
    /// `.app` bundle is stamped with, so a release that drifts from the workspace's would ship a
    /// binary whose About panel and whose Finder entry disagree. The packager itself receives the
    /// full `release-iteration` from `scripts/packager_config.py`; the committed file carries the
    /// release, and this is what keeps the two from parting.
    #[test]
    fn the_packager_manifest_agrees_with_the_workspace_release() {
        let packager = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packager.json"));
        let expected = format!("\"version\": \"{}\"", env!("CARGO_PKG_VERSION"));
        assert!(
            packager.contains(&expected),
            "packager.json must carry {expected:?}; it is the one version copy that cannot be \
             derived, so this test is what keeps it from drifting"
        );
    }
}
