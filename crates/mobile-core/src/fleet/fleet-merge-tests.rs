use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::fleet::fleet_merge::merge_inbox;
use crate::fleet::fleet_merge_kit::{card, view};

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
