use std::time::Duration;

use serde_json::json;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};

use crate::approval::wait_for_approval;
use crate::fake_opencode::{FakeOpenCode, collect, fake_with, next_event};
use crate::steer::{hold, steer};

fn deny(id: &str) -> ApprovalDecision {
    ApprovalDecision {
        native_id: id.into(),
        allow: false,
    }
}

fn skip(id: &str) -> QuestionAnswer {
    QuestionAnswer {
        native_id: id.into(),
        answers: Vec::new(),
        skipped: true,
    }
}

fn order_log(fake: &FakeOpenCode) -> String {
    std::fs::read_to_string(fake.log.join("order")).unwrap_or_default()
}

/* a steer waits behind per_1; per_2's denial is queued while per_3's is in flight */
async fn queued_denial_survives_a_late_confirmation() -> String {
    let extra = json!({
        "reply_fail": "permission", "reply_fail_ids": ["per_1", "per_2"],
        "reply_landed": ["per_1"], "reply_event_delay": 0.4, "reply_delay": 0.4
    });
    let fake = fake_with("permission-three-turn", extra);
    let (_adapter, mut handle) = fake.start(hold(Duration::from_secs(1)), fake.request());
    let pause = |millis| tokio::time::sleep(Duration::from_millis(millis));

    wait_for_approval(&mut handle).await;
    pause(300).await;
    handle.decisions.try_send(deny("per_1")).unwrap();
    pause(500).await;
    handle.steers.try_send(steer("do this instead")).unwrap();
    pause(100).await;
    handle.decisions.try_send(deny("per_3")).unwrap();
    pause(100).await;
    handle.decisions.try_send(deny("per_2")).unwrap();
    pause(1800).await;

    let posted = order_log(&fake);

    handle.request_interrupt();
    collect(&mut handle).await;

    posted
}

#[tokio::test]
async fn a_late_confirmation_does_not_release_a_steer_past_a_queued_denial() {
    let runs: Vec<_> = (0..8)
        .map(|_| tokio::spawn(queued_denial_survives_a_late_confirmation()))
        .collect();

    for run in runs {
        let posted = run.await.unwrap();

        assert!(
            !posted.contains("steer"),
            "steer passed per_2's denial: {posted}"
        );
    }
}

/* a denial arriving while a skip is being delivered must land before the steer */
#[tokio::test]
async fn a_denial_arriving_during_a_skip_is_drained_before_the_steer() {
    let extra = json!({
        "reply_fail": "permission", "reply_fail_ids": ["per_2"], "reply_fail_once": ["per_1"],
        "reply_delay": 0.4
    });
    let fake = fake_with("ask-mix-turn", extra);
    let (_adapter, mut handle) = fake.start(hold(Duration::from_secs(1)), fake.request());
    let pause = |millis| tokio::time::sleep(Duration::from_millis(millis));

    wait_for_approval(&mut handle).await;
    pause(300).await;
    handle.decisions.try_send(deny("per_1")).unwrap();
    pause(500).await;
    handle.steers.try_send(steer("do this instead")).unwrap();
    pause(100).await;
    handle.decisions.try_send(deny("per_3")).unwrap();
    pause(100).await;
    handle.decisions.try_send(deny("per_1")).unwrap();
    handle.answers.try_send(skip("frm_1")).unwrap();
    pause(850).await;
    handle.decisions.try_send(deny("per_2")).unwrap();
    pause(1500).await;

    let posted = order_log(&fake);

    handle.request_interrupt();
    collect(&mut handle).await;

    assert!(
        !posted.contains("steer"),
        "steer passed per_2's denial: {posted}"
    );
}

#[tokio::test]
async fn an_unsupported_question_that_could_not_be_cancelled_holds_the_steer() {
    let fake = fake_with("question-turn", json!({"reply_fail": "form"}));
    let (_adapter, mut handle) = fake.start(hold(Duration::from_secs(1)), fake.request());
    let started = next_event(&mut handle).await;

    assert!(
        matches!(started, Some(AdapterEvent::SessionStarted { .. })),
        "{started:?}"
    );

    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let requests =
                std::fs::read_to_string(fake.log.join("requests.jsonl")).unwrap_or_default();

            if requests
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .any(|call| {
                    call["method"] == "DELETE"
                        && call["path"]
                            .as_str()
                            .is_some_and(|path| path.contains("/form/frm_1?"))
                })
            {
                break;
            }

            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the unsupported form was never cancelled");
    handle.steers.try_send(steer("do this instead")).unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while handle.steers.capacity() != handle.steers.max_capacity() {
            assert!(
                !handle.steers.is_closed(),
                "turn ended before reading the steer"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the steer was never read");

    handle.request_interrupt();
    collect(&mut handle).await;

    let posted = order_log(&fake);

    assert!(!posted.contains("steer"), "{posted}");
}

#[tokio::test]
async fn a_listing_that_shows_the_ask_gone_releases_the_held_steer() {
    let extra = json!({
        "reply_fail": "permission", "reply_landed": ["per_1"], "reply_quiet": true
    });
    let fake = fake_with("permission-reconnect-turn", extra);
    let (_adapter, mut handle) = fake.start(hold(Duration::from_millis(300)), fake.request());

    wait_for_approval(&mut handle).await;
    handle.decisions.try_send(deny("per_1")).unwrap();
    handle.steers.try_send(steer("do this instead")).unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(
        order_log(&fake),
        "",
        "held until OpenCode lists the ask gone"
    );

    collect(&mut handle).await;

    assert!(order_log(&fake).contains("steer"), "never released");
}
