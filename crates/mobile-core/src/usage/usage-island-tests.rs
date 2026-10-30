use markhor_contract::usage_limits::{AgentLimits, LimitWindow, LimitsSource, UsageLimits};

use super::*;
use crate::ffi::ffi_records::AgentKind;

const NOW: i64 = 1_793_275_200_000;
const RESET: &str = "2026-10-29T14:12:00Z";

fn agent(harness: Harness, fractions: &[Option<f64>]) -> AgentLimits {
    let windows = fractions
        .iter()
        .enumerate()
        .map(|(index, used_fraction)| LimitWindow {
            id: format!("w{index}"),
            label: if index == 0 { "5-hour" } else { "Weekly" }.to_owned(),
            used_fraction: *used_fraction,
            resets_at: Some(RESET.to_owned()),
        })
        .collect();

    AgentLimits {
        harness,
        source: LimitsSource::Reported,
        latest: Some(UsageLimits {
            harness,
            account_id: None,
            windows,
            plan: None,
            observed_at: "2026-10-29T11:55:00Z".to_owned(),
        }),
    }
}

#[test]
fn the_most_used_five_hour_window_leads_and_the_rest_follow() {
    let claude = agent(Harness::Claude, &[Some(0.62), Some(0.31)]);
    let codex = agent(Harness::Codex, &[Some(0.94)]);
    let view = island_view(&[claude, codex], NOW).unwrap();
    let labels: Vec<_> = view
        .others
        .iter()
        .map(|limit| limit.label.as_str())
        .collect();

    assert_eq!(view.primary.agent, AgentKind::Codex);
    assert_eq!(view.primary.percent, 94);
    assert_eq!(view.primary.reset_text, "2h 12m");
    assert_eq!(labels, ["Claude Code 5-hour", "Claude Code weekly"]);
}

#[test]
fn no_reading_means_no_island() {
    let silent = AgentLimits {
        harness: Harness::Pi,
        latest: None,
        source: LimitsSource::Unsupported,
    };

    assert_eq!(island_view(&[silent], NOW), None);
    assert_eq!(island_view(&[agent(Harness::Claude, &[None])], NOW), None);
}

#[test]
fn the_newest_reading_stamps_the_island() {
    let view = island_view(&[agent(Harness::Claude, &[Some(0.5)])], NOW).unwrap();

    assert_eq!(view.observed_at_ms, NOW - 5 * 60_000);
}
