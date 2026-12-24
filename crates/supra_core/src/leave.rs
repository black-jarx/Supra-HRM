use serde::{Deserialize, Serialize};

/// Pure integer leave accrual result (stored in minutes — zero floating-point drift).
/// 1 standard workday = 480 minutes (8 hours).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccrualOutcome {
    pub new_carryover_minutes: i64,
    pub new_accrued_minutes: i64,
    pub capped_off_minutes: i64,
}

/// Calculate monthly leave accrual and balance cap using exact integer arithmetic.
pub fn calculate_leave_accrual(
    current_accrued_minutes: i64,
    carryover_minutes: i64,
    used_minutes: i64,
    accrual_minutes_monthly: i64,
    max_balance_minutes: i64,
    months_elapsed: i64,
) -> AccrualOutcome {
    let raw_add = accrual_minutes_monthly.saturating_mul(months_elapsed.max(0));
    let tentative_accrued = current_accrued_minutes.saturating_add(raw_add);
    let net_before_cap = carryover_minutes
        .saturating_add(tentative_accrued)
        .saturating_sub(used_minutes);

    if max_balance_minutes > 0 && net_before_cap > max_balance_minutes {
        let excess = net_before_cap - max_balance_minutes;
        AccrualOutcome {
            new_carryover_minutes: carryover_minutes,
            new_accrued_minutes: tentative_accrued.saturating_sub(excess).max(0),
            capped_off_minutes: excess,
        }
    } else {
        AccrualOutcome {
            new_carryover_minutes: carryover_minutes,
            new_accrued_minutes: tentative_accrued,
            capped_off_minutes: 0,
        }
    }
}

/// Apply year-end carryover cap in integer minutes.
pub fn apply_carryover_cap(remaining_minutes: i64, carryover_cap_minutes: i64) -> i64 {
    remaining_minutes.max(0).min(carryover_cap_minutes.max(0))
}

/// Check whether two inclusive ISO-8601 date ranges (`YYYY-MM-DD`) overlap.
pub fn date_ranges_overlap(a_start: &str, a_end: &str, b_start: &str, b_end: &str) -> bool {
    a_start <= b_end && b_start <= a_end
}

/// Format integer minutes as human-readable days (e.g. `480` -> `1.0d`, `720` -> `1.5d`).
pub fn format_minutes_as_days(minutes: i64) -> String {
    let sign = if minutes < 0 { "-" } else { "" };
    let abs = minutes.unsigned_abs();
    let tenths = (abs * 10 + 240) / 480;
    format!("{}{}.{}d", sign, tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accrual_respects_max_balance_cap() {
        let out = calculate_leave_accrual(4800, 960, 480, 960, 6240, 2);
        assert_eq!(out.new_carryover_minutes, 960);
        assert_eq!(out.new_accrued_minutes, 5760);
        assert_eq!(out.capped_off_minutes, 960);
    }

    #[test]
    fn carryover_cap_clamps_excess() {
        assert_eq!(apply_carryover_cap(4800, 2400), 2400);
        assert_eq!(apply_carryover_cap(1200, 2400), 1200);
        assert_eq!(apply_carryover_cap(-100, 2400), 0);
    }

    #[test]
    fn overlap_detection_works() {
        assert!(date_ranges_overlap("2026-05-01", "2026-05-05", "2026-05-04", "2026-05-08"));
        assert!(!date_ranges_overlap("2026-05-01", "2026-05-03", "2026-05-04", "2026-05-06"));
    }
}
