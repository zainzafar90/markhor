use crate::ffi::ffi_records::{AgentKind, ConnectionState};
use crate::ffi::ffi_records_inbox::{
    AwayReason, AwayStop, AwaySummary, CardStatus, InboxCard, InboxSnapshot,
};
use crate::ffi::ffi_records_usage::{LimitLevel, UsageIsland, UsageLimit};
use crate::fleet::fleet_merge::{ServerView, merge_connection, merge_inbox};
use crate::fleet::fleet_merge_usage::merge_usage;

fn card(id: &str, status: CardStatus, active: i64) -> InboxCard {
    InboxCard {
        id: id.into(),
        server_id: String::new(),
        server_name: None,
        title: id.into(),
        project_id: None,
        project_name: None,
        agent: AgentKind::Claude,
        status,
        steps_done: 0,
        steps_total: 0,
        active_at_ms: active,
        waiting_since_ms: None,
        ask: None,
        fail_reason: None,
        unsent_note: None,
        changes: None,
        unread: false,
        pinned: false,
    }
}

fn snapshot(cards: Vec<InboxCard>) -> InboxSnapshot {
    InboxSnapshot {
        revision: 1,
        connection: ConnectionState::Connected,
        updating: false,
        server_newer: false,
        cards,
        shelf: Vec::new(),
        away: None,
        offline_servers: Vec::new(),
    }
}

fn view(id: &str, name: Option<&str>, cards: Vec<InboxCard>) -> ServerView {
    ServerView {
        id: id.into(),
        name: name.map(str::to_owned),
        connection: ConnectionState::Connected,
        snapshot: snapshot(cards),
    }
}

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
fn one_server_passes_through_unchanged_with_no_label() {
    let one = view("primary", None, vec![card("a", CardStatus::Working, 1)]);
    let merged = merge_inbox(std::slice::from_ref(&one));

    assert_eq!(merged.cards.len(), 1);
    assert_eq!(merged.cards[0].server_id, "primary");
    assert_eq!(merged.cards[0].server_name, None);
    assert_eq!(merged.revision, one.snapshot.revision);
}

#[test]
fn two_servers_mix_in_triage_order_and_carry_their_names() {
    let merged = merge_inbox(&[
        view(
            "mac",
            Some("Mac"),
            vec![card("mac-working", CardStatus::Working, 9)],
        ),
        view(
            "vps",
            Some("VPS"),
            vec![card("vps-needs-you", CardStatus::NeedsYou, 1)],
        ),
    ]);
    let ids: Vec<&str> = merged.cards.iter().map(|each| each.id.as_str()).collect();

    assert_eq!(ids, vec!["vps-needs-you", "mac-working"]);
    assert_eq!(merged.cards[0].server_name.as_deref(), Some("VPS"));
    assert_eq!(merged.cards[0].server_id, "vps");
}

#[test]
fn the_same_chat_id_on_two_servers_stays_two_cards() {
    let merged = merge_inbox(&[
        view(
            "mac",
            Some("Mac"),
            vec![card("same", CardStatus::Working, 1)],
        ),
        view(
            "vps",
            Some("VPS"),
            vec![card("same", CardStatus::Working, 2)],
        ),
    ]);

    assert_eq!(merged.cards.len(), 2);
    assert_ne!(merged.cards[0].server_id, merged.cards[1].server_id);
}

#[test]
fn one_offline_server_is_named_and_all_offline_names_none() {
    let mut down = view("vps", Some("VPS"), Vec::new());
    let up = view("mac", Some("Mac"), Vec::new());

    down.connection = ConnectionState::Offline;

    let some_down = merge_inbox(&[up.clone(), down.clone()]);

    assert_eq!(some_down.offline_servers, vec!["VPS"]);
    assert_eq!(some_down.connection, ConnectionState::Connected);

    let mut also_down = up;

    also_down.connection = ConnectionState::Offline;

    let all_down = merge_inbox(&[also_down, down]);

    assert!(all_down.offline_servers.is_empty());
    assert_eq!(all_down.connection, ConnectionState::Offline);
}

#[test]
fn a_suspended_app_is_not_called_offline() {
    let mut mac = view("mac", Some("Mac"), Vec::new());
    let mut vps = view("vps", Some("VPS"), Vec::new());

    mac.connection = ConnectionState::Suspended;
    vps.connection = ConnectionState::Suspended;

    let merged = merge_inbox(&[mac, vps]);

    assert_eq!(merged.connection, ConnectionState::Suspended);
    assert!(merged.offline_servers.is_empty());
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

#[test]
fn merging_500_cards_stays_quick() {
    let cards = |prefix: &str| {
        (0..250)
            .map(|index| card(&format!("{prefix}{index}"), CardStatus::Working, index))
            .collect::<Vec<_>>()
    };
    let views = [
        view("mac", Some("Mac"), cards("m")),
        view("vps", Some("VPS"), cards("v")),
    ];
    let started = std::time::Instant::now();

    assert_eq!(merge_inbox(&views).cards.len(), 500);
    assert!(started.elapsed() < std::time::Duration::from_millis(100));
}
