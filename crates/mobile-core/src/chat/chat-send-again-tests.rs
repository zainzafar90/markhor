use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::mpsc::channel;
use std::time::Duration;

use zenro_contract::command::CommandStatus;
use zenro_contract::ids::CommandId;

use crate::cache::cache_outbox::OutboxStore;
use crate::chat::chat_delivery_kit::{
    CHAT, ORIGIN, Rig, accepted, command, down, exhaust, ok, rig, server_has,
};
use crate::chat::chat_derived_id::{RETRY_FAILED, SEND_AGAIN, derived_id};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_request::{Reply, Request};
use crate::wire::wire_stub::gone;

const OK: &str = r#"{"environment_id":"01920000-0000-7000-8000-000000000001"}"#;

fn healthy(request: &Request, _: usize) -> Result<Reply, String> {
    match request.path.ends_with("/resolve") {
        true => ok(OK),
        false => accepted(),
    }
}

fn ids_sent(rig: &Rig) -> HashSet<String> {
    rig.commands()
        .iter()
        .filter_map(|body| serde_json::from_str::<serde_json::Value>(body).ok())
        .filter_map(|body| body["command_id"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_double_tap_on_send_again_submits_one_command_id() {
    let rig = rig(healthy);
    let old = CommandId::new_v7();

    server_has(&rig, old, "run the tests", CommandStatus::DispatchUnknown);

    let id = old.to_string();
    let (first, second) = tokio::join!(
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
    );

    exhaust().await;

    let expected = derived_id(SEND_AGAIN, old).to_string();

    assert_eq!(first.unwrap(), expected);
    assert_eq!(second.unwrap(), expected);
    assert_eq!(rig.posts(), 1);
    assert_eq!(ids_sent(&rig), HashSet::from([expected]));
}

#[tokio::test(start_paused = true)]
async fn send_again_waits_for_the_cancel_and_reports_its_failure() {
    let rig = rig(|request, _| match request.path.ends_with("/resolve") {
        true => gone(500),
        false => accepted(),
    });
    let old = CommandId::new_v7();

    server_has(&rig, old, "again", CommandStatus::DispatchUnknown);

    let result = rig
        .ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await;

    exhaust().await;

    assert!(result.is_err());
    assert_eq!(rig.posts(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_relaunch_mid_send_again_reuses_the_same_derived_id() {
    let rig = rig(|request, count| match request.path.ends_with("/resolve") {
        true => ok(OK),
        false if count <= 9 => down(),
        false => accepted(),
    });
    let old = CommandId::new_v7();
    let derived = derived_id(SEND_AGAIN, old);

    server_has(&rig, old, "again", CommandStatus::DispatchUnknown);
    rig.ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await
        .unwrap();
    exhaust().await;

    let disk = OutboxStore::new(rig.dir.path().to_str().unwrap().into());
    let saved = disk.pending(ORIGIN).unwrap();

    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].command.command_id, derived);

    let reopened = open(rig.session.clone(), CHAT).unwrap();

    reopened
        .resolve_real(&derived.to_string(), SendResolution::Retry)
        .await
        .unwrap();
    exhaust().await;

    assert_eq!(ids_sent(&rig), HashSet::from([derived.to_string()]));
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn retry_on_a_failed_run_twice_submits_one_id() {
    let rig = rig(healthy);
    let failed = CommandId::new_v7();

    server_has(&rig, failed, "build it", CommandStatus::Failed);

    let id = failed.to_string();
    let (first, second) = tokio::join!(
        rig.ctx.resolve_real(&id, SendResolution::Retry),
        rig.ctx.resolve_real(&id, SendResolution::Retry),
    );

    exhaust().await;
    rig.ctx
        .resolve_real(&id, SendResolution::Retry)
        .await
        .unwrap();
    exhaust().await;

    let expected = derived_id(RETRY_FAILED, failed).to_string();

    assert_eq!(first.unwrap(), expected);
    assert_eq!(second.unwrap(), expected);
    assert_eq!(rig.posts(), 1);
    assert_eq!(ids_sent(&rig), HashSet::from([expected]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_late_success_of_the_original_after_send_again_sends_nothing_more() {
    let (release, gate) = channel::<()>();
    let gate = Mutex::new(gate);
    let rig = rig(move |request, count| {
        if request.path.ends_with("/commands") && count == 1 {
            gate.lock().unwrap().recv().ok();
        }

        healthy(request, count)
    });
    let sent = command("late");
    let old = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    wait_in_flight(&rig).await;
    server_has(&rig, old, "late", CommandStatus::DispatchUnknown);
    rig.ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await
        .unwrap();
    release.send(()).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;

    let derived = derived_id(SEND_AGAIN, old).to_string();

    assert_eq!(ids_sent(&rig), HashSet::from([old.to_string(), derived]));
    assert_eq!(rig.posts(), 2);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

pub async fn wait_in_flight(rig: &Rig) {
    for _ in 0..200 {
        if rig
            .session
            .outbox
            .pending(ORIGIN)
            .unwrap()
            .iter()
            .any(|each| each.in_flight)
        {
            return;
        }

        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    panic!("the delivery never went out");
}
