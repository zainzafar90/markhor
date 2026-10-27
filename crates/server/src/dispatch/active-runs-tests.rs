use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc;
use zenro_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use zenro_contract::ids::{CommandId, RunId};

use super::*;
use crate::dispatch::active_run_delivery::Job;

type Log = Arc<Mutex<Vec<String>>>;

fn decision(native_id: &str) -> ApprovalDecision {
    ApprovalDecision {
        native_id: native_id.to_owned(),
        allow: false,
    }
}

fn steer_input(text: &str) -> SteerInput {
    SteerInput {
        command_id: CommandId::new_v7(),
        text: text.to_owned(),
    }
}

/* one-slot channels, a slow decision reader, one shared arrival log */
fn agent(runs: &ActiveRuns, run_id: RunId, decisions_open: bool) -> Log {
    let log: Log = Arc::default();
    let (decisions, mut decisions_rx) = mpsc::channel::<ApprovalDecision>(1);
    let (answers, _answers_rx) = mpsc::channel::<QuestionAnswer>(1);
    let (steers, mut steers_rx) = mpsc::channel::<SteerInput>(1);
    let seen = log.clone();

    if decisions_open {
        tokio::spawn(async move {
            while let Some(decision) = decisions_rx.recv().await {
                seen.lock().unwrap().push(decision.native_id);
                tokio::time::sleep(Duration::from_millis(30)).await;
            }
        });
    }

    let seen = log.clone();

    tokio::spawn(async move {
        let _answers_rx = _answers_rx;

        while let Some(steer) = steers_rx.recv().await {
            seen.lock().unwrap().push(steer.text);
        }
    });
    runs.attach_replies(run_id, decisions, answers, steers);

    log
}

async fn arrived(log: &Log, count: usize) -> Vec<String> {
    for _ in 0..100 {
        if log.lock().unwrap().len() >= count {
            break;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    log.lock().unwrap().clone()
}

#[tokio::test]
async fn declines_reach_the_agent_in_order_before_the_steer_despite_a_full_channel() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let log = agent(&runs, run_id, true);
    let declined = Declined {
        decisions: vec![decision("a"), decision("b"), decision("c")],
        answers: Vec::new(),
    };

    runs.steer(run_id, declined, steer_input("steer"));

    let seen = arrived(&log, 4).await;
    let decisions: Vec<_> = seen.iter().filter(|text| *text != "steer").collect();
    let steer_at = seen.iter().position(|text| text == "steer").unwrap();

    assert_eq!(decisions, ["a", "b", "c"]);
    /* the last decision only fits once "b" was read */
    assert!(steer_at >= 2, "{seen:?}");
}

#[tokio::test]
async fn a_failed_decline_holds_that_steer_and_every_later_one() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let log = agent(&runs, run_id, false);
    let declined = Declined {
        decisions: vec![decision("a")],
        answers: Vec::new(),
    };

    runs.steer(run_id, declined, steer_input("first"));
    runs.steer(run_id, Declined::default(), steer_input("second"));
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(log.lock().unwrap().is_empty());
}

/* the reader starts late: nothing may time out into a drop */
#[tokio::test]
async fn a_reader_slower_than_any_timeout_still_gets_every_decline() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let log: Log = Arc::default();
    let (decisions, mut decisions_rx) = mpsc::channel::<ApprovalDecision>(1);
    let (answers, _answers_rx) = mpsc::channel::<QuestionAnswer>(1);
    let (steers, mut steers_rx) = mpsc::channel::<SteerInput>(1);
    let seen = log.clone();

    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(6)).await;

        while let Some(decision) = decisions_rx.recv().await {
            seen.lock().unwrap().push(decision.native_id);
        }
    });

    let seen = log.clone();

    tokio::spawn(async move {
        while let Some(steer) = steers_rx.recv().await {
            seen.lock().unwrap().push(steer.text);
        }
    });
    runs.attach_replies(run_id, decisions, answers, steers);

    let declined = Declined {
        decisions: vec![decision("a"), decision("b"), decision("c")],
        answers: Vec::new(),
    };

    runs.steer(run_id, declined, steer_input("steer"));

    for _ in 0..200 {
        if log.lock().unwrap().len() >= 4 {
            break;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let seen = log.lock().unwrap().clone();

    assert_eq!(seen.iter().filter(|text| *text != "steer").count(), 3);
    assert!(seen.contains(&"steer".to_owned()), "{seen:?}");
}

#[tokio::test]
async fn an_ordinary_decision_queued_before_a_steer_is_handed_over_before_it() {
    let runs = ActiveRuns::default();
    let run_id = RunId::new_v7();
    let _interrupt = runs.register(run_id);
    let (decisions, mut decisions_rx) = mpsc::channel::<ApprovalDecision>(1);
    let (answers, _answers_rx) = mpsc::channel::<QuestionAnswer>(1);
    let (steers, mut steers_rx) = mpsc::channel::<SteerInput>(1);

    /* the agent has not read its one slot yet */
    decisions.send(decision("filler")).await.unwrap();
    runs.attach_replies(run_id, decisions, answers, steers);

    let (ack, acked) = tokio::sync::oneshot::channel();

    runs.deliver(
        run_id,
        Job::Decision {
            decision: decision("earlier"),
            ack,
        },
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
