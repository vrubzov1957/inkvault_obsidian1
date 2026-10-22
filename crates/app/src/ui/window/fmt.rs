//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use fmt::*;` in `mod.rs` keep every call site
//! unchanged.

use super::chrome_helpers::AUTO_COMMIT_ONCE_A_DAY_MINUTES;
use super::*;
use crate::i18n::tr;

pub(super) fn git_auto_commit_interval_label(minutes: u32) -> String {
    match minutes {
        0 => "Off".into(),
        60 => tr("Every hour").into(),
        // The ladder's last step, and the only one the reader names as a habit rather than an
        // interval: "every 24 hours" is arithmetic, "once a day" is the thing they asked for. The
        // constant is the ladder's own, so the label cannot outlive the step it names.
        AUTO_COMMIT_ONCE_A_DAY_MINUTES => tr("Once a day").into(),
        minutes if minutes % 60 == 0 => format!("Every {} hours", minutes / 60),
        minutes => format!("Every {minutes} min"),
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

pub(super) fn relative_modified_label(value: Option<SystemTime>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let Ok(age) = SystemTime::now().duration_since(value) else {
        return "изм. сейчас".into();
    };
    let seconds = age.as_secs();
    if seconds < 60 {
        "изм. сейчас".into()
    } else if seconds < 3_600 {
        format!("изм. {} мин. назад", seconds / 60)
    } else if seconds < 86_400 {
        format!("изм. {} ч. назад", seconds / 3_600)
    } else if seconds < 30 * 86_400 {
        format!("изм. {} дн. назад", seconds / 86_400)
    } else {
        format!("изм. {} мес. назад", seconds / (30 * 86_400))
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
    #[test]
    fn the_last_rung_is_named_once_a_day() {
        assert_eq!(
            git_auto_commit_interval_label(AUTO_COMMIT_ONCE_A_DAY_MINUTES),
            "Once a day"
        );
        assert_eq!(git_auto_commit_interval_label(0), "Off");
        assert_eq!(git_auto_commit_interval_label(5), "Every 5 min");
        assert_eq!(git_auto_commit_interval_label(60), "Every hour");
        assert_eq!(git_auto_commit_interval_label(120), "Every 2 hours");
    }
}
