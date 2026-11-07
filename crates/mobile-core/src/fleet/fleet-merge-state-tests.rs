use crate::ffi::ffi_records::{AgentKind, ConnectionState};
use crate::ffi::ffi_records_inbox::{AwayReason, AwayStop, AwaySummary};
use crate::ffi::ffi_records_usage::{LimitLevel, UsageIsland, UsageLimit};
use crate::fleet::fleet_merge::{merge_connection, merge_inbox};
use crate::fleet::fleet_merge_kit::view;
use crate::fleet::fleet_merge_usage::merge_usage;

fn away(stops: Vec<AwayStop>, since_ms: i64, needs_you: u32) -> AwaySummary {
    AwaySummary {
        label: format!("{since_ms}"),
        since_ms,
        needs_you,
        failed: 0,
        stops,
    }
}

fn stop(reason: AwayReason) -> AwayStop {
    AwayStop {
        id: "chat".into(),
        server_id: String::new(),
        reason,
    }
}

fn limit(key: &str, percent: u32) -> UsageLimit {
    UsageLimit {
        key: key.into(),
        agent: AgentKind::Claude,
        label: "Claude weekly".into(),
        percent,
        level: LimitLevel::Ok,
        reset_text: String::new(),
    }
}

fn island(primary: UsageLimit, others: Vec<UsageLimit>) -> UsageIsland {
    UsageIsland {
        primary,
        others,
        observed_at_ms: 5,
    }
}

#[test]
fn merge_connection_takes_the_best_state() {
    use ConnectionState::{Connected, Connecting, Offline, Reconnecting, Unpaired};

    assert_eq!(merge_connection(&[]), Unpaired);
    assert_eq!(merge_connection(&[Offline]), Offline);
    assert_eq!(merge_connection(&[Offline, Reconnecting]), Reconnecting);
    assert_eq!(merge_connection(&[Connecting, Offline]), Connecting);
    assert_eq!(merge_connection(&[Offline, Connected]), Connected);
}

#[test]
fn any_server_updating_or_newer_shows_through() {
    let mut newer = view("vps", Some("VPS"), Vec::new());

    newer.snapshot.server_newer = true;
    newer.snapshot.updating = true;

    let merged = merge_inbox(&[view("mac", Some("Mac"), Vec::new()), newer]);

    assert!(merged.server_newer);
    assert!(merged.updating);
}

#[test]
fn away_counts_add_up_and_stops_keep_their_server() {
    let mut mac = view("mac", Some("Mac"), Vec::new());
    let mut vps = view("vps", Some("VPS"), Vec::new());

    mac.snapshot.away = Some(away(vec![stop(AwayReason::Finished)], 200, 1));
    vps.snapshot.away = Some(away(vec![stop(AwayReason::Asked)], 100, 2));

    let merged = merge_inbox(&[mac, vps]).away.unwrap();

    assert_eq!(merged.needs_you, 3);
    assert_eq!(merged.since_ms, 100);
    assert_eq!(merged.label, "100");
    assert_eq!(merged.stops[0].server_id, "vps");
    assert_eq!(merged.stops[1].server_id, "mac");
}

#[test]
fn usage_leads_with_the_fullest_limit_and_names_its_server() {
    let island = merge_usage(&[
        (
            "mac".into(),
            Some("Mac".into()),
            island(limit("a", 40), vec![limit("b", 10)]),
        ),
        (
            "vps".into(),
            Some("VPS".into()),
            island(limit("a", 80), Vec::new()),
        ),
    ])
    .unwrap();

    assert_eq!(island.primary.label, "VPS Claude weekly");
    assert_eq!(island.primary.percent, 80);
    assert_eq!(island.others.len(), 2);
    assert_eq!(island.others[0].label, "Mac Claude weekly");
    assert_ne!(island.primary.key, island.others[0].key);
}

#[test]
fn one_servers_usage_keeps_its_labels() {
    let one = island(limit("a", 40), Vec::new());
    let merged = merge_usage(&[("primary".into(), None, one.clone())]).unwrap();

    assert_eq!(merged, one);
}
