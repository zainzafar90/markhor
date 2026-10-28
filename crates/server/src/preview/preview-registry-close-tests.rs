use super::test_raw::*;
use super::test_rig::*;

#[tokio::test]
async fn one_device_closing_keeps_the_slot_for_another_device_that_signed_in() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let tablet = rig.sign_in(&slot, Some("tablet"), "/").await;

    rig.sign_in(&slot, Some("phone"), "/").await;

    assert!(rig.previews.close(rig.chat, slot.slot, Some("phone")).await);
    assert_eq!(rig.previews.list(rig.chat).await.len(), 1);
    assert_eq!(
        raw(slot.gateway_port, &get("/", Some(&tablet)))
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn the_last_device_closing_retires_the_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;

    rig.sign_in(&slot, Some("tablet"), "/").await;
    rig.sign_in(&slot, Some("phone"), "/").await;

    assert!(rig.previews.close(rig.chat, slot.slot, Some("phone")).await);
    assert!(
        rig.previews
            .close(rig.chat, slot.slot, Some("tablet"))
            .await
    );
    assert!(rig.previews.list(rig.chat).await.is_empty());
    assert!(refused(slot.gateway_port).await);
}

#[tokio::test]
async fn the_closing_device_loses_its_own_cookie_even_when_the_slot_stays() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let phone = rig.sign_in(&slot, Some("phone"), "/").await;

    rig.sign_in(&slot, Some("tablet"), "/").await;
    rig.previews.close(rig.chat, slot.slot, Some("phone")).await;

    assert_eq!(
        raw(slot.gateway_port, &get("/", Some(&phone))).await.status,
        401
    );
}
