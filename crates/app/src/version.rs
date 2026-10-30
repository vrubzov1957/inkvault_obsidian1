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

/// What the About panel names about this build (iteration 104, item 2).
///
/// The reader asked for the version to live **inside** the program rather than in the status bar, and
/// for that screen to be able to answer a bug report: which release, which iteration, how it was
/// compiled, for which target, and from which commit. Every field is a compile-time fact — nothing
/// here is read from the vault, the settings or the clock — so two runs of the same build cannot
/// disagree, and the About window and the Settings section are the same values by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildInfo {
    /// The joined version, identical to [`VERSION`].
    pub version: &'static str,
    /// `Cargo.toml`'s `[workspace.package] version`, without the iteration.
    pub release: &'static str,
    /// The iteration, or `0` for a release build.
    pub iteration: u32,
    /// Cargo's profile the binary was compiled under: `dev`, `release`, `profiling`.
    pub profile: &'static str,
    /// The target triple the binary was compiled for, as Cargo named it.
    pub target: &'static str,
    /// The source commit the build was made from, when the build was told. The release workflow
    /// passes `GITHUB_SHA` so a downloaded artifact can name its own tree; a local build answers
    /// `unknown` rather than inventing one.
    pub commit: &'static str,
}

/// The About panel's facts, all of them compile-time constants.
#[must_use]
pub fn build_info() -> BuildInfo {
    BuildInfo {
        version: VERSION,
        release: env!("CARGO_PKG_VERSION"),
        iteration: iteration(),
        profile: env!("INKVAULT_BUILD_PROFILE"),
        target: env!("INKVAULT_BUILD_TARGET"),
        commit: env!("INKVAULT_BUILD_COMMIT"),
    }
}

/// The iteration the build was stamped with, or `0` for a release.
///
/// Emitted by `build.rs` rather than parsed back out of [`VERSION`]: the join drops a non-positive
/// iteration entirely, and a suffix parser would have to re-derive the same rule in a second place.
#[must_use]
fn iteration() -> u32 {
    env!("INKVAULT_BUILD_ITERATION").parse::<u32>().unwrap_or(0)
}

/// The Cargo features this binary was compiled with, as short names a reader can read.
///
/// `spelling-ru` and `spelling-en` are the project's only Cargo features (`crates/app/Cargo.toml`),
/// and they are load-bearing: with a language off the correction popup offers nothing for it. Naming
/// them here is what makes a bug report say *which* build was tested, which is the whole reason the
/// About panel exists. A feature added later is one arm in this function, and the test below fails if
/// the list stops matching the manifest's `[features]` table.
#[must_use]
pub fn build_features() -> Vec<&'static str> {
    let mut features = Vec::new();
    if cfg!(feature = "spelling-ru") {
        features.push("spelling-ru");
    }
    if cfg!(feature = "spelling-en") {
        features.push("spelling-en");
    }
    features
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

    /// Iteration 104, item 2: the About panel describes **this** build, not a remembered one.
    ///
    /// Each field is re-derived from the compile-time facts a build script and Cargo set, so a tree
    /// that stopped emitting one of them fails here rather than printing `unknown` beside a version.
    #[test]
    fn the_build_info_describes_the_binary_that_is_running() {
        let info = build_info();
        assert_eq!(info.version, VERSION);
        assert_eq!(info.release, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.iteration, normalised_iteration() as u32);
        assert!(
            !info.profile.is_empty() && info.profile != "unknown",
            "the build profile must be named: {}",
            info.profile
        );
        assert!(
            info.target.split('-').count() >= 3,
            "the target must be a triple, not a guess: {}",
            info.target
        );
        assert!(
            !info.commit.is_empty(),
            "a missing commit is spelled `unknown`, never an empty field"
        );
    }

    /// The feature list is the app manifest's `[features]` table, and each entry is reported exactly
    /// when the compiler actually has it on. A feature added to the manifest without an arm in
    /// [`build_features`] is a build fact the About panel would silently stop reporting, so the table
    /// is read here rather than trusted to stay still.
    #[test]
    fn every_cargo_feature_is_reported_when_it_is_compiled_in() {
        const APP_MANIFEST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
        // The section header, not the word: the manifest mentions `[features]` in a comment above
        // the dependencies, and splitting on the bare word treated that comment as the table.
        let table = APP_MANIFEST
            .split("\n[features]\n")
            .nth(1)
            .and_then(|rest| rest.split("\n[").next())
            .expect("the app manifest has a [features] table");
        let declared: Vec<&str> = table
            .lines()
            .filter_map(|line| line.split('=').next().map(str::trim))
            .filter(|name| !name.is_empty() && !name.starts_with('#'))
            .filter(|name| *name != "default")
            .collect();
        assert!(!declared.is_empty());
        let reported = build_features();
        for feature in &declared {
            // A feature with no arm here fails the test by name: that is the reminder to teach
            // `build_features` about it, which is the whole point of reading the table.
            let compiled = match *feature {
                "spelling-ru" => cfg!(feature = "spelling-ru"),
                "spelling-en" => cfg!(feature = "spelling-en"),
                other => panic!("app feature {other} has no About-panel arm"),
            };
            assert_eq!(
                reported.contains(feature),
                compiled,
                "the About panel disagrees with cfg! about {feature}"
            );
        }
        assert!(
            reported.iter().all(|feature| declared.contains(feature)),
            "the panel names a feature the manifest does not declare: {reported:?}"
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
