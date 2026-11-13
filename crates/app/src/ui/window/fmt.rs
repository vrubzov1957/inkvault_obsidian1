//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use fmt::*;` in `mod.rs` keep every call site
//! unchanged.

use super::chrome_helpers::AUTO_COMMIT_ONCE_A_DAY_MINUTES;
use super::*;
use crate::i18n::{tr, tr_args};

/// The auto-commit interval, named the way the reader asked for it.
///
/// Iteration 95, item 4: the two arithmetic branches used to be `format!("Every {} hours", …)` and
/// `format!("Every {minutes} min")` — hardcoded English in a file whose siblings were already
/// translated, which is the exact shape of a label that stays English forever: the ladder's named
/// rungs ("Every hour", "Once a day") went through `tr` and its computed rungs did not, so a Russian
/// build read "Каждый час", "Раз в день", "Every 15 min". The counts travel as slots so a translator
/// can put them where the language puts them.
pub(super) fn git_auto_commit_interval_label(minutes: u32) -> String {
    match minutes {
        0 => tr("Off").into(),
        60 => tr("Every hour").into(),
        // The ladder's last step, and the only one the reader names as a habit rather than an
        // interval: "every 24 hours" is arithmetic, "once a day" is the thing they asked for. The
        // constant is the ladder's own, so the label cannot outlive the step it names.
        AUTO_COMMIT_ONCE_A_DAY_MINUTES => tr("Once a day").into(),
        // `minutes % 60 == 0` and not 60 rules out 60, so this branch is always plural.
        minutes if minutes % 60 == 0 => tr_args(
            "Every {hours} hours",
            &[("hours", &(minutes / 60).to_string())],
        ),
        minutes => tr_args("Every {minutes} min", &[("minutes", &minutes.to_string())]),
    }
}

/// This vault's automatic-commit interval: its own override, or the app setting it follows.
///
/// The fallback is spelled out rather than hidden (iteration 112, item 9): "Automatic (Every 15 min)"
/// tells the reader both that this vault has no opinion and what that currently means, and it is the
/// only way to tell "inherited" from "set to the same number here".
pub(super) fn vault_git_interval_label(value: Option<u32>, app_default: u32) -> String {
    match value {
        None => tr_args(
            "App default ({interval})",
            &[("interval", &git_auto_commit_interval_label(app_default))],
        ),
        Some(minutes) => git_auto_commit_interval_label(minutes),
    }
}

/// The next state of this vault's override: follow the app, off, then the same ladder the app row
/// uses, and back to following the app.
pub(super) fn next_vault_git_interval(value: Option<u32>) -> Option<u32> {
    match value {
        None => Some(0),
        Some(minutes) => match next_git_auto_commit_interval(minutes) {
            0 => None,
            next => Some(next),
        },
    }
}

/// The four enum labels the interface draws, one literal per arm.
///
/// The core owns each enum *and* its `label()`, and the label it returns is the English text —
/// which is exactly a message id. Translating it here rather than there is forced by the layering:
/// the core has no interface and therefore no catalog, so `tr` cannot be called from it.
///
/// Spelling the mapping out arm by arm rather than writing `tr(mode.label())` is forced by the
/// layer's own guard: `scripts/i18n_catalog.py` refuses a computed message id, because a translator
/// reads the source for ids and `tr(some_expression)` hides one. A literal per arm is the only
/// shape that is both translated and visible to the catalog. The `match` is exhaustive, so a new
/// variant cannot be added without this file failing to compile — which is the point: an
/// untranslated new mode would otherwise appear as English in the one language nobody tests.
pub(super) fn tree_sort_label(mode: TreeSortMode) -> &'static str {
    match mode {
        TreeSortMode::NameAscending => tr("Name A-Z"),
        TreeSortMode::NameDescending => tr("Name Z-A"),
        TreeSortMode::ModifiedNewest => tr("Modified newest"),
        TreeSortMode::ModifiedOldest => tr("Modified oldest"),
        TreeSortMode::CreatedNewest => tr("Created newest"),
        TreeSortMode::CreatedOldest => tr("Created oldest"),
        TreeSortMode::Manual => tr("Manual"),
    }
}

pub(super) fn minimap_mode_label(mode: MinimapMode) -> &'static str {
    match mode {
        MinimapMode::Off => tr("Off"),
        MinimapMode::Auto => tr("Auto"),
        MinimapMode::Always => tr("Always"),
    }
}

pub(super) fn right_pane_mode_label(mode: RightPaneMode) -> &'static str {
    match mode {
        RightPaneMode::Outline => tr("Outline"),
        RightPaneMode::Tabs => tr("Tabs"),
    }
}

pub(super) fn tts_request_mode_label(mode: inkvault_core::session::TtsRequestMode) -> &'static str {
    match mode {
        inkvault_core::session::TtsRequestMode::Auto => tr("Auto"),
        inkvault_core::session::TtsRequestMode::Sequential => tr("Sequential"),
        inkvault_core::session::TtsRequestMode::Parallel => tr("Parallel"),
    }
}

/// The shell profile's name, as a message id per arm.
///
/// Separate from the three above only because the type lives in `inkvault_core::shell` rather than
/// `session`; the reasoning is identical.
pub(super) fn shell_profile_label(profile: ShellProfile) -> &'static str {
    match profile {
        ShellProfile::Standard => tr("Standard"),
        ShellProfile::Code => tr("Code"),
        ShellProfile::Notes => tr("Notes"),
    }
}

pub(super) fn breadcrumb_parts(path: &str, budget: usize) -> Vec<String> {
    let mut parts = path
        .split('/')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if parts.is_empty() {
        return parts;
    }
    if parts.len() == 1 {
        parts[0] = middle_ellipsis(&parts[0], budget.max(16));
        return parts;
    }
    let total = parts.iter().map(String::len).sum::<usize>() + parts.len().saturating_sub(1);
    if total <= budget {
        return parts;
    }
    let first = middle_ellipsis(&parts[0], 16);
    let file = middle_ellipsis(parts.last().expect("non-empty breadcrumb"), 34);
    let parent = (parts.len() > 2).then(|| middle_ellipsis(&parts[parts.len() - 2], 18));
    let mut compact = vec![first, "…".into()];
    if let Some(parent) = parent {
        compact.push(parent);
    }
    compact.push(file);
    compact
}

pub(super) fn middle_ellipsis(value: &str, max_chars: usize) -> String {
    let chars = value.chars().collect::<Vec<_>>();
    if chars.len() <= max_chars || max_chars < 5 {
        return value.to_owned();
    }
    let left = (max_chars - 1) * 3 / 5;
    let right = max_chars - 1 - left;
    let mut compact = chars[..left].iter().collect::<String>();
    compact.push('…');
    compact.extend(chars[chars.len() - right..].iter());
    compact
}

/// The breadcrumb's `(… ago)` suffix.
///
/// Iteration 95, item 4: this was six hardcoded Russian literals — the one place in the interface
/// where a *Russian* build read correctly and an English one did not, which is the mirror image of
/// the usual defect and therefore invisible to anyone reviewing in Russian. The age ladder is not
/// language: the five bands are the same in both, so they are structure and the sentences are
/// messages. The Russian translations are the literals this function used to return, unchanged, so
/// the Russian breadcrumb is byte-identical to what shipped.
pub(super) fn relative_modified_label(value: Option<SystemTime>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let seconds = SystemTime::now()
        .duration_since(value)
        .map(|age| age.as_secs())
        // A modification stamp in the future is a clock that moved, not an error: it is younger
        // than "just now" by every measure the reader cares about.
        .unwrap_or(0);
    if seconds < 60 {
        tr("edited just now").into()
    } else if seconds < 3_600 {
        tr_args(
            "edited {minutes} min ago",
            &[("minutes", &(seconds / 60).to_string())],
        )
    } else if seconds < 86_400 {
        tr_args(
            "edited {hours} h ago",
            &[("hours", &(seconds / 3_600).to_string())],
        )
    } else if seconds < 30 * 86_400 {
        tr_args(
            "edited {days} d ago",
            &[("days", &(seconds / 86_400).to_string())],
        )
    } else {
        tr_args(
            "edited {months} mo ago",
            &[("months", &(seconds / (30 * 86_400)).to_string())],
        )
    }
}

pub(super) fn soft_wrap_filename(value: &str) -> String {
    const MAX_RUN: usize = 22;
    let mut out = String::with_capacity(value.len() + value.len() / MAX_RUN);
    let mut run = 0usize;
    for ch in value.chars() {
        out.push(ch);
        run += 1;
        let natural_break = matches!(ch, '/' | '\\' | '-' | '_' | '.' | ' ');
        if natural_break || run >= MAX_RUN {
            if !ch.is_whitespace() {
                out.push('\u{200b}');
            }
            run = 0;
        }
    }
    out
}

pub(super) fn utc_timestamp_label(value: Option<SystemTime>) -> String {
    let Some(value) = value else {
        return tr("Unknown").into();
    };
    let Ok(duration) = value.duration_since(UNIX_EPOCH) else {
        return tr("Before Unix epoch").into();
    };
    let seconds = duration.as_secs().min(i64::MAX as u64) as i64;
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

// Howard Hinnant's civil-from-days transform. Keeping this tiny formatter local avoids pulling a
// date/time dependency into the core file metadata path just for a hover tooltip.

pub(super) fn civil_from_days(days_since_unix_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_unix_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 }.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096).div_euclid(365);
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2).div_euclid(153);
    let d = doy - (153 * mp + 2).div_euclid(5) + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m, d)
}

#[cfg(test)]
mod tests {
    use super::chrome_helpers::{AUTO_COMMIT_ONCE_A_DAY_MINUTES, next_git_auto_commit_interval};
    use super::*;
    use std::time::Duration;

    /// Both periods the reader asked for (iteration 84, item 4) must be reachable from "off" by
    /// clicking, and the cycle must come back to "off" — a ladder that never returns to 0 has no way
    /// to switch auto-commit off again.
    #[test]
    fn the_auto_commit_cycle_reaches_five_minutes_and_a_day_and_returns_to_off() {
        let mut seen = Vec::new();
        let mut minutes = 0;
        for _ in 0..12 {
            minutes = next_git_auto_commit_interval(minutes);
            if minutes == 0 {
                break;
            }
            seen.push(minutes);
        }
        assert!(seen.contains(&5), "five minutes is missing from {seen:?}");
        assert!(
            seen.contains(&AUTO_COMMIT_ONCE_A_DAY_MINUTES),
            "a day is missing from {seen:?}"
        );
        assert_eq!(minutes, 0, "the cycle must end at off, not run on");
        assert_eq!(
            next_git_auto_commit_interval(AUTO_COMMIT_ONCE_A_DAY_MINUTES),
            0,
            "the last rung must lead back to off"
        );
    }

    /// The label of the last rung is the reader's own phrase, and it is derived from the same
    /// constant the ladder uses, so the step and its name cannot drift apart.
    ///
    /// Asserted against the message ids rather than against English text: the tests in this binary
    /// run in threads and one of them flips the process-wide language, so a literal "Every 5 min"
    /// here would pass alone and fail in a full run. What is being pinned is the *arithmetic* — that
    /// 5 stays minutes, that 120 becomes 2 hours, that 60 and a day are the two named rungs — and
    /// that survives the change.
    #[test]
    fn the_last_rung_is_named_once_a_day() {
        assert_eq!(
            git_auto_commit_interval_label(AUTO_COMMIT_ONCE_A_DAY_MINUTES),
            tr("Once a day")
        );
        assert_eq!(git_auto_commit_interval_label(0), tr("Off"));
        assert_eq!(
            git_auto_commit_interval_label(5),
            tr_args("Every {minutes} min", &[("minutes", "5")])
        );
        assert_eq!(git_auto_commit_interval_label(60), tr("Every hour"));
        assert_eq!(
            git_auto_commit_interval_label(120),
            tr_args("Every {hours} hours", &[("hours", "2")])
        );
        // 90 minutes is the one interval that must not take the hours branch: rounding it to "2"
        // would name a period the ladder does not offer.
        assert_eq!(
            git_auto_commit_interval_label(90),
            tr_args("Every {minutes} min", &[("minutes", "90")])
        );
    }

    /// The breadcrumb's suffix is a message, not a Russian literal (iteration 95, item 4). The
    /// bands are pinned by *age*, so a stamp slightly in the past lands in "just now" and one a day
    /// old lands in days, whatever the language.
    #[test]
    fn the_relative_label_picks_a_band_and_never_returns_russian_untranslated() {
        let now = SystemTime::now();
        assert_eq!(
            relative_modified_label(Some(now)),
            tr("edited just now"),
            "a fresh stamp is 'just now'"
        );
        assert_eq!(
            relative_modified_label(Some(now - Duration::from_secs(120))),
            tr_args("edited {minutes} min ago", &[("minutes", "2")])
        );
        assert_eq!(
            relative_modified_label(Some(now - Duration::from_secs(2 * 3_600))),
            tr_args("edited {hours} h ago", &[("hours", "2")])
        );
        assert_eq!(
            relative_modified_label(Some(now - Duration::from_secs(2 * 86_400))),
            tr_args("edited {days} d ago", &[("days", "2")])
        );
        assert_eq!(
            relative_modified_label(Some(now - Duration::from_secs(90 * 86_400))),
            tr_args("edited {months} mo ago", &[("months", "3")])
        );
        // No stamp is an empty suffix, not the word "Unknown": the breadcrumb omits the parenthesised
        // group entirely, and a word there would put "(Unknown)" beside a file nobody touched.
        assert_eq!(relative_modified_label(None), "");
    }
}
