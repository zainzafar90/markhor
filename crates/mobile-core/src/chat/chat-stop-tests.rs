use std::time::Duration;

use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{ORIGIN, Rig, accepted, command, exhaust, rig};
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

fn held(rig: &Rig, id: &CommandId) -> bool {
    rig.session
        .outbox
        .pending(ORIGIN)
        .unwrap()
        .iter()
        .any(|each| each.command.command_id == *id)
}

#[tokio::test(start_paused = true)]
async fn stop_before_the_worker_runs_sends_nothing_and_leaves_a_held_record() {
    let rig = rig(|_, _| accepted());
    let sent = command("stop me");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    rig.ctx
        .resolve_real(&id.to_string(), SendResolution::Stop)
        .await
        .unwrap();
    exhaust().await;

    assert_eq!(rig.posts(), 0);
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
    assert!(held(&rig, &id));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stop_racing_delivery_admission_never_sends_after_stop_returns() {
    let rig = rig(|_, _| accepted());
    let mut stopped = 0;

    for n in 0..100 {
        let sent = command(&format!("race {n}"));
        let id = sent.command_id;

        rig.ctx.queue_pending(sent).unwrap();

        if rig
            .ctx
            .resolve_real(&id.to_string(), SendResolution::Stop)
            .await
            .is_err()
        {
            continue;
        }

        stopped += 1;
        idle(&rig, &id).await;

        let seen = sends_of(&rig, &id);

        tokio::time::sleep(Duration::from_millis(5)).await;
        assert_eq!(
            sends_of(&rig, &id),
            seen,
            "a send began after Stop returned"
        );
    }

    assert!(stopped > 10, "the race never happened: {stopped}");
}

async fn idle(rig: &Rig, id: &CommandId) {
    for _ in 0..500 {
        let busy = rig
            .session
            .outbox
            .pending(ORIGIN)
            .unwrap()
            .iter()
            .any(|each| each.command.command_id == *id && each.in_flight);

        if !busy {
            return;
        }

        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

fn sends_of(rig: &Rig, id: &CommandId) -> usize {
    let id = id.to_string();

    rig.commands()
        .iter()
        .filter(|body| body.contains(&id))
        .count()
}
