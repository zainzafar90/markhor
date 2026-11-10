use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::adapter::{ApprovalAnswer, ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::ids::{CommandId, RunId};
use tokio::sync::mpsc;

use super::*;

type Log = Arc<Mutex<Vec<String>>>;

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

/* one-slot channels, slow reader, shared arrival log */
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
    /* last decision fits only once b was read */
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

/* reader starts late; timeouts must not drop */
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

#[test]
fn an_install_gate_refuses_new_runs_until_dropped() {
    let runs = ActiveRuns::default();
    let running = RunId::new_v7();

    assert!(runs.register(running).is_some());
    assert_eq!(runs.gate_when_idle().err(), Some(1));

    runs.remove(running);

    let gate = runs.gate_when_idle().unwrap();

    assert!(runs.register(RunId::new_v7()).is_none());
    assert_eq!(runs.count(), 0);

    drop(gate);
    assert!(runs.register(RunId::new_v7()).is_some());
}
