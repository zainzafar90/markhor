use zenro_contract::harness::Harness;
use zenro_contract::unix_time::unix_millis;
use zenro_contract::usage_limits::AgentLimits;

use crate::ffi::ffi_records_usage::{UsageIsland, UsageLimit};
use crate::inbox::inbox_agent::agent_kind;
use crate::usage::usage_limit::{reset_short, window_view};

fn harness_label(harness: Harness) -> &'static str {
    match harness {
        Harness::Claude => "Claude Code",
        Harness::Codex => "Codex",
        Harness::Opencode => "OpenCode",
        Harness::Pi => "Pi",
        Harness::Acp => "ACP agent",
        Harness::Fake => "Fake",
    }
}

struct Reading {
    limits: Vec<UsageLimit>,
    observed_at_ms: i64,
}

fn reading_of(agent: &AgentLimits, now: i64) -> Option<Reading> {
    let latest = agent.latest.as_ref()?;
    let limits = latest
        .windows
        .iter()
        .map(|window| window_view(window, now))
        .filter_map(|view| {
            Some(UsageLimit {
                key: format!("{}:{}", agent.harness.as_str(), view.id),
                agent: agent_kind(agent.harness),
                label: format!(
                    "{} {}",
                    harness_label(agent.harness),
                    view.label.to_lowercase()
                ),
                percent: view.percent?,
                level: view.level,
                reset_text: reset_short(&view.reset),
            })
        })
        .collect();

    Some(Reading {
        limits,
        observed_at_ms: unix_millis(&latest.observed_at).unwrap_or(0),
    })
}

/* None: no agent has a reading, so the pill is not shown */
pub fn island_view(agents: &[AgentLimits], now: i64) -> Option<UsageIsland> {
    let readings: Vec<_> = agents.iter().filter_map(|a| reading_of(a, now)).collect();
    let mut primary: Option<&UsageLimit> = None;

    for first in readings.iter().filter_map(|each| each.limits.first()) {
        if primary.is_none_or(|best| first.percent > best.percent) {
            primary = Some(first);
        }
    }

    let primary = primary?.clone();
    let others = readings
        .iter()
        .flat_map(|each| each.limits.iter())
        .filter(|limit| limit.key != primary.key)
        .cloned()
        .collect();

    Some(UsageIsland {
        primary,
        others,
        observed_at_ms: readings.iter().map(|each| each.observed_at_ms).max()?,
    })
}

#[cfg(test)]
#[path = "usage-island-tests.rs"]
mod tests;
