use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{ApprovalAnswer, ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::ids::{CommandId, RunId};
use tokio::sync::mpsc;

use super::*;
use crate::dispatch::active_run_delivery::{Acked, Job, Settlement};

fn decision(native_id: &str) -> ApprovalDecision {
    ApprovalDecision {
        native_id: native_id.to_owned(),
        answer: ApprovalAnswer::Deny,
    }
}

fn steer_input(text: &str) -> SteerInput {
    SteerInput {
        command_id: CommandId::new_v7(),
        text: text.to_owned(),
    }
}

#[tokio::test]
async fn an_ordinary_decision_queued_before_a_steer_is_handed_over_before_it() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let (decisions, mut decisions_rx) = mpsc::channel::<ApprovalDecision>(1);
    let (answers, _answers_rx) = mpsc::channel::<QuestionAnswer>(1);
    let (steers, mut steers_rx) = mpsc::channel::<SteerInput>(1);

    /* agent has not read its one slot yet */
    decisions.send(decision("filler")).await.unwrap();
    runs.attach_replies(run_id, decisions, answers, steers);

    let (ack, acked) = tokio::sync::oneshot::channel();

    runs.deliver(
        run_id,
        Job::Decision(Acked {
            message: decision("earlier"),
            ack,
            settlement: Arc::default(),
        }),
    );
    runs.steer(run_id, Declined::default(), steer_input("later"));
    tokio::time::sleep(Duration::from_millis(200)).await;

    assert!(
        steers_rx.try_recv().is_err(),
        "the steer overtook a decision"
    );
    assert_eq!(decisions_rx.recv().await.unwrap().native_id, "filler");
    acked.await.unwrap();
    assert_eq!(decisions_rx.recv().await.unwrap().native_id, "earlier");
    assert_eq!(steers_rx.recv().await.unwrap().text, "later");
}

/* slow steer holds worker; later decision times out */
#[tokio::test]
async fn a_decision_the_caller_expired_is_never_sent_when_the_worker_reaches_it() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let (decisions, mut decisions_rx) = mpsc::channel::<ApprovalDecision>(1);
    let (answers, _answers_rx) = mpsc::channel::<QuestionAnswer>(1);
    let (steers, mut steers_rx) = mpsc::channel::<SteerInput>(1);

    steers.send(steer_input("filler")).await.unwrap();
    runs.attach_replies(run_id, decisions, answers, steers);
    runs.steer(run_id, Declined::default(), steer_input("slow"));

    let (ack, acked) = tokio::sync::oneshot::channel();
    let settlement = Arc::new(Settlement::default());

    runs.deliver(
        run_id,
        Job::Decision(Acked {
            message: ApprovalDecision {
                native_id: "late".to_owned(),
                answer: ApprovalAnswer::Allow,
            },
            ack,
            settlement: settlement.clone(),
        }),
    );
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert!(settlement.expire(), "the worker had not claimed it yet");
    assert_eq!(steers_rx.recv().await.unwrap().text, "filler");
    assert_eq!(steers_rx.recv().await.unwrap().text, "slow");
    tokio::time::sleep(Duration::from_millis(200)).await;

    assert!(
        decisions_rx.try_recv().is_err(),
        "an expired Allow was sent"
    );
    assert!(acked.await.is_err());
}

#[tokio::test]
async fn a_decision_the_worker_holds_cannot_be_expired() {
    let settlement = Settlement::default();

    assert!(settlement.claim());
    assert!(!settlement.expire());
}
