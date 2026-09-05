use inkvault_core::session::FrecencyEntry;

const HOUR_MS: i64 = 60 * 60 * 1_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const WEEK_MS: i64 = 7 * DAY_MS;
const MONTH_MS: i64 = 30 * DAY_MS;

#[must_use]
pub fn score(entry: &FrecencyEntry, now_ms: i64) -> f32 {
    let age = now_ms.saturating_sub(entry.last_used_ms).max(0);
    let recency_weight = if age < HOUR_MS {
        4.0
    } else if age < DAY_MS {
        2.0
    } else if age < WEEK_MS {
        1.5
    } else if age < MONTH_MS {
        1.0
    } else {
        0.5
    };
    entry.hits as f32 * recency_weight
}

#[must_use]
pub fn score_for_key(entries: &[FrecencyEntry], key: &str, now_ms: i64) -> f32 {
    entries
        .iter()
        .find(|entry| entry.key == key)
        .map_or(0.0, |entry| score(entry, now_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_usage_outweighs_stale_usage_at_equal_frequency() {
        let now = 40 * DAY_MS;
        let recent = FrecencyEntry {
            key: "recent".into(),
            hits: 4,
            last_used_ms: now - HOUR_MS / 2,
        };
        let old = FrecencyEntry {
            key: "old".into(),
            hits: 4,
            last_used_ms: now - 35 * DAY_MS,
        };
        assert!(score(&recent, now) > score(&old, now));
    }
}
