use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::run_end::NoticeKind;
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start, text_of};

fn lost_notice(events: &[AdapterEvent]) -> Option<String> {
    events.iter().find_map(|event| match event {
        AdapterEvent::Notice(notice) if notice.kind == NoticeKind::ContextLost => {
            Some(notice.text.clone())
        }
        _ => None,
    })
}

#[tokio::test]
async fn a_later_turn_resumes_with_session_load_when_the_agent_advertises_it() {
    let fake = FakeAcp::new(json!({ "load_session": true, "prompt": [{ "echo": true }] }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(
        fake.methods(),
        ["initialize", "session/load", "session/prompt"]
    );
    assert!(matches!(
        &events[0],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == "agent-session-9"
    ));
    assert_eq!(text_of(&events), "you said: again");
    assert_eq!(lost_notice(&events), None);
}

#[tokio::test]
async fn an_agent_that_only_resumes_gets_session_resume() {
    let fake = FakeAcp::new(json!({ "resume": true, "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));

    run_to_end(&mut handle).await;

    assert_eq!(
        fake.methods(),
        ["initialize", "session/resume", "session/prompt"]
    );
}

#[tokio::test]
async fn an_agent_that_offers_both_gets_resume_so_nothing_is_replayed() {
    let fake = FakeAcp::new(json!({ "load_session": true, "resume": true, "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));

    run_to_end(&mut handle).await;

    assert_eq!(
        fake.methods(),
        ["initialize", "session/resume", "session/prompt"]
    );
}

#[tokio::test]
async fn a_load_that_replays_and_then_goes_quiet_is_finished_without_its_answer() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "load_never_answers": true,
        "load_replay": [
            { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "OLD ANSWER" } },
        ],
        "prompt": [{ "update": { "sessionUpdate": "agent_message_chunk",
                                 "content": { "type": "text", "text": "new" } } }],
    }));
    let mut request = fake.resumed("again", "agent-session-9");

    /* the early finish carries no modes */
    request.controls.permission_mode = PermissionMode::FullAccess;

    let (_adapter, mut handle) = start(&fake, request);
    let events = run_to_end(&mut handle).await;

    assert_eq!(text_of(&events), "new");
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(
        fake.methods(),
        ["initialize", "session/load", "session/prompt"]
    );
}

#[tokio::test]
async fn a_slow_load_with_no_replay_is_still_waited_for() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "restore_sleep": 2.5,
        "prompt": [],
    }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(lost_notice(&events), None);
}

#[tokio::test]
async fn a_slow_mode_verified_agent_keeps_the_modes_from_initialize() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "init_meta": { "modeState": {
            "currentModeId": "default",
            "availableModes": [{ "id": "default", "name": "Default" }],
        } },
        "load_replay": [
            { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "old" } },
        ],
        "restore_sleep": 3,
        "prompt": [],
    }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert!(fake.methods().contains(&"session/prompt".to_owned()));
}

#[tokio::test]
async fn an_agent_with_neither_gets_a_fresh_session_and_the_seam_row() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(
        fake.methods(),
        ["initialize", "session/new", "session/prompt"]
    );
    assert!(
        lost_notice(&events)
            .unwrap()
            .starts_with("This agent can't resume")
    );
    assert!(matches!(
        &events[0],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == "agent-session-1"
    ));
}

#[tokio::test]
async fn history_replayed_during_a_load_is_not_shown_twice() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "load_replay": [
            { "sessionUpdate": "user_message_chunk", "content": { "type": "text", "text": "OLD QUESTION" } },
            { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "OLD ANSWER" } },
        ],
        "prompt": [{ "update": { "sessionUpdate": "agent_message_chunk",
                                 "content": { "type": "text", "text": "new" } } }],
    }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(text_of(&events), "new");
}

#[tokio::test]
async fn a_session_the_agent_no_longer_has_falls_back_to_fresh_with_the_lost_notice() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "restore_error": { "code": -32002, "message": "Session not found" },
        "prompt": [],
    }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(
        fake.methods(),
        [
            "initialize",
            "session/load",
            "session/new",
            "session/prompt"
        ]
    );
    assert!(lost_notice(&events).is_some());
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
}

#[tokio::test]
async fn any_other_restore_failure_fails_the_turn_and_keeps_the_session_for_a_retry() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "restore_error": { "code": -32603, "message": "disk error" },
        "prompt": [],
    }));
    let (_adapter, mut handle) = start(&fake, fake.resumed("again", "agent-session-9"));
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("disk error"));
    assert!(!fake.methods().contains(&"session/new".to_owned()));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::SessionStarted { .. }))
    );
}
