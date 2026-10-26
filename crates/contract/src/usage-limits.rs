use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::{AccountId, EnvironmentId};

/* used_fraction 0..1; null: not reported, never 0 */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LimitWindow {
    pub id: String,
    pub label: String,
    pub used_fraction: Option<f64>,
    pub resets_at: Option<String>,
}

/* one agent frame or probe, before merging */
#[derive(Debug, Clone, PartialEq)]
pub struct ObservedLimits {
    pub windows: Vec<LimitWindow>,
    pub plan: Option<String>,
}

/* data of usage.limits_observed; latest per agent */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageLimits {
    pub harness: Harness,
    /* none: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<AccountId>,
    pub windows: Vec<LimitWindow>,
    pub plan: Option<String>,
    pub observed_at: String,
}

/* whether the agent ever reports limits */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitsSource {
    Reported,
    Unsupported,
}

/* latest null: never observed; source says why */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentLimits {
    pub harness: Harness,
    pub latest: Option<UsageLimits>,
    pub source: LimitsSource,
}

/* latest null: this account never ran a turn that reported */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountLimits {
    pub account_id: AccountId,
    pub harness: Harness,
    pub label: String,
    pub latest: Option<UsageLimits>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LimitsReply {
    pub environment_id: EnvironmentId,
    pub agents: Vec<AgentLimits>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<AccountLimits>,
}

/* past the cap reads as full */
pub fn used_fraction(value: f64) -> Option<f64> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }

    Some(value.min(1.0))
}

/* whole seconds, UTC, Z suffix */
pub fn rfc3339_from_unix(seconds: i64) -> Option<String> {
    let days = seconds.div_euclid(86_400);
    let second_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);

    if !(0..=9999).contains(&year) {
        return None;
    }

    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        second_of_day / 3_600,
        second_of_day % 3_600 / 60,
        second_of_day % 60
    ))
}

/* Howard Hinnant's civil_from_days */
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_seconds_format_as_utc() {
        assert_eq!(rfc3339_from_unix(0).unwrap(), "1970-01-01T00:00:00Z");
        assert_eq!(
            rfc3339_from_unix(1_792_843_200).unwrap(),
            "2026-10-24T12:00:00Z"
        );
        assert_eq!(
            rfc3339_from_unix(951_782_400).unwrap(),
            "2000-02-29T00:00:00Z"
        );
        assert_eq!(rfc3339_from_unix(i64::MAX / 2), None);
    }

    #[test]
    fn fractions_clamp_and_reject_garbage() {
        assert_eq!(used_fraction(0.25), Some(0.25));
        assert_eq!(used_fraction(1.4), Some(1.0));
        assert_eq!(used_fraction(-0.1), None);
        assert_eq!(used_fraction(f64::NAN), None);
    }
}
