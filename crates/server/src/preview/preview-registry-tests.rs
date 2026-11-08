use markhor_contract::ids::ConversationId;
use markhor_contract::preview::{GatewayState, MAX_SLOTS};

use super::test_raw::*;
use super::test_rig::*;
use crate::preview::access::Grant;
use crate::preview::registry::Previews;
use crate::preview::registry_types::{OpenError, TicketError};
use crate::preview::scan::Found;
use crate::preview::slot::Limits;
use crate::preview::target::Refusal;

#[tokio::test]
async fn opening_the_same_preview_twice_gives_back_the_same_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let first = rig
        .previews
        .open(rig.chat, found(&up, std::process::id()))
        .await
        .unwrap();
    let again = rig
        .previews
        .open(rig.chat, found(&up, std::process::id()))
        .await
        .unwrap();

    assert!(!first.replayed);
    assert!(again.replayed);
    assert_eq!(first.slot, again.slot);
}

#[tokio::test]
async fn the_pool_holds_ten_previews_and_refuses_the_eleventh() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();

    for _ in 0..MAX_SLOTS {
        let chat = ConversationId::new_v7();

        rig.previews
            .open(chat, found(&up, std::process::id()))
            .await
            .unwrap();
    }

    let eleventh = rig
        .previews
        .open(ConversationId::new_v7(), found(&up, std::process::id()))
        .await;

    assert!(matches!(eleventh, Err(OpenError::Limit)));
}

#[tokio::test]
async fn closing_a_slot_frees_its_port_and_ends_its_cookies() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;

    assert_eq!(
        raw(slot.gateway_port, &get("/", Some(&cookie)))
            .await
            .status,
        200
    );
    assert!(rig.previews.close(rig.chat, slot.slot, None).await);
    assert!(refused(slot.gateway_port).await);
    assert!(rig.previews.list(rig.chat).await.is_empty());
    assert!(!rig.previews.close(rig.chat, slot.slot, None).await);
}

#[tokio::test]
async fn another_chat_cannot_close_or_sign_in_to_a_slot_it_does_not_own() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let stranger = ConversationId::new_v7();
    let grant = Grant {
        owner: None,
        path: "/".to_owned(),
        ui_origin: None,
    };

    assert!(!rig.previews.close(stranger, slot.slot, None).await);
    assert!(matches!(
        rig.previews
            .ticket(stranger, slot.slot, grant, || Ok(true))
            .await,
        Err(TicketError::NoSuchSlot)
    ));
    assert_eq!(rig.previews.list(rig.chat).await.len(), 1);
}

#[tokio::test]
async fn a_pid_that_is_already_gone_cannot_be_opened() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();

    child.wait().unwrap();

    let opened = rig.previews.open(rig.chat, found(&up, pid)).await;

    assert!(matches!(opened, Err(OpenError::Gone)));
}

#[tokio::test]
async fn markhors_own_port_other_hosts_and_low_ports_are_never_upstreams() {
    let rig = Rig::new();
    let own = std::process::id();

    rig.previews.set_server_port(7420);

    for (text, expected) in [
        ("127.0.0.1:7420", Refusal::Reserved),
        ("169.254.169.254:8080", Refusal::NotLoopback),
        ("10.0.0.1:8080", Refusal::NotLoopback),
        ("127.0.0.1:80", Refusal::Privileged),
    ] {
        let target = Found {
            addr: text.parse().unwrap(),
            pid: own,
            label: "web",
        };
        let opened = rig.previews.open(rig.chat, target).await;

        assert!(
            matches!(opened, Err(OpenError::Refused(why)) if why == expected),
            "{text}"
        );
    }
}

#[tokio::test]
async fn a_slots_own_gateway_port_is_never_an_upstream() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let loop_back = Found {
        addr: format!("127.0.0.1:{}", slot.gateway_port).parse().unwrap(),
        pid: std::process::id(),
        label: "web",
    };
    let opened = rig.previews.open(ConversationId::new_v7(), loop_back).await;

    assert!(matches!(opened, Err(OpenError::Refused(Refusal::Reserved))));
}

#[tokio::test]
async fn under_a_public_bind_the_gateway_is_off_and_opens_nothing() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let (_stop, shutdown) = tokio::sync::watch::channel(false);
    let dir = tempfile::tempdir().unwrap();
    let off = Previews::new(None, dir.path().to_path_buf(), Limits::default(), shutdown);
    let opened = off
        .open(ConversationId::new_v7(), found(&up, std::process::id()))
        .await;

    assert_eq!(off.gateway(), GatewayState::PublicBind);
    assert!(matches!(opened, Err(OpenError::Off)));
}

#[tokio::test]
async fn stopping_the_server_closes_every_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;

    rig.stop.send_replace(true);

    assert!(refused(slot.gateway_port).await);
    assert!(rig.previews.list(rig.chat).await.is_empty());
}

#[tokio::test]
async fn a_ticket_is_refused_when_the_live_check_says_off() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let grant = Grant {
        owner: Some("phone".to_owned()),
        path: "/".to_owned(),
        ui_origin: None,
    };
    let refused = rig
        .previews
        .ticket(rig.chat, slot.slot, grant, || Ok(false))
        .await;

    assert!(matches!(refused, Err(TicketError::Off)));
}
