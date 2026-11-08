/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts */
use markhor_contract::adapter::{AdapterEvent, SessionCut, TurnEndStatus};
use markhor_contract::ids::{NativeSessionId, RunId};
use serde_json::{Value, json};

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake_with, fast_timeouts};

async fn fork_in(fake: &FakeOpenCode, source: &str) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId(source.into());
    request.cut = Some(SessionCut {
        drops_run: Some(RunId::new_v7()),
        keep_until: Some("msg_dropped".into()),
        new_session_id: NativeSessionId("ignored".into()),
        single: false,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

fn moves(fake: &FakeOpenCode) -> Vec<Value> {
    fake.requests()
        .into_iter()
        .filter(|request| {
            request["path"]
                .as_str()
                .is_some_and(|path| path.ends_with("/move"))
        })
        .collect()
}

#[tokio::test]
async fn a_fork_that_landed_elsewhere_is_moved_to_the_chat_directory() {
    let fake = fake_with(
        "fork-source-turn",
        json!({ "fork_directory": "/source/tree" }),
    );
    let events = fork_in(&fake, "ses_existing1").await;
    let moved = moves(&fake);

    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0]["method"], "POST");
    assert!(
        moved[0]["path"]
            .as_str()
            .unwrap()
            .starts_with("/api/session/ses_fork")
    );
    assert_eq!(
        moved[0]["body"]["directory"],
        fake.cwd.display().to_string()
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_fork_already_in_the_chat_directory_is_not_moved() {
    let fake = fake_with("fork-source-turn", json!({}));

    fork_in(&fake, "ses_existing1").await;

    assert!(moves(&fake).is_empty());
}

#[tokio::test]
async fn a_busy_source_is_never_forked() {
    let fake = fake_with(
        "text-turn",
        json!({ "busy": { "session": "ses_existing1", "polls": 1 } }),
    );
    let events = fork_in(&fake, "ses_existing1").await;

    assert!(
        fake.calls("POST", "/api/session/ses_existing1/fork")
            .is_empty()
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
}
