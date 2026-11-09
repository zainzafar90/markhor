use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, text_of};

const SESSION: &str = "agent-session-1";

fn warm_fake() -> FakeAcp {
    FakeAcp::new(json!({ "prompt": [{ "echo": true }] }))
}

fn first(fake: &FakeAcp, chat: ConversationId) -> TurnRequest {
    TurnRequest {
        conversation_id: chat,
        keep_warm: true,
        ..fake.request("one")
    }
}

fn second(fake: &FakeAcp, chat: ConversationId) -> TurnRequest {
    TurnRequest {
        conversation_id: chat,
        keep_warm: true,
        ..fake.resumed("two", SESSION)
    }
}

async fn turn(adapter: &impl Adapter, request: TurnRequest) -> Vec<AdapterEvent> {
    let mut handle = adapter.start_turn(request).unwrap();

    run_to_end(&mut handle).await
}

fn starts(fake: &FakeAcp) -> usize {
    fake.methods().iter().filter(|m| *m == "initialize").count()
}

#[tokio::test]
async fn the_next_turn_reuses_the_running_agent_without_replaying_the_session() {
    let fake = warm_fake();
    let adapter = fake.adapter();
    let chat = ConversationId::new_v7();
    let one = turn(&adapter, first(&fake, chat)).await;

    assert!(one.contains(&AdapterEvent::Parked));
    assert_eq!(adapter.warm_chats(), [chat]);

    let two = turn(&adapter, second(&fake, chat)).await;

    assert_eq!(text_of(&two), "you said: two");
    assert_eq!(ended(&two).0, TurnEndStatus::Completed);
    assert!(matches!(
        &two[0],
        AdapterEvent::SessionStarted { native_session_id, .. } if native_session_id.0 == SESSION
    ));
    assert_eq!(
        fake.methods(),
        [
            "initialize",
            "session/new",
            "session/prompt",
            "session/prompt"
        ]
    );
}

#[tokio::test]
async fn releasing_a_parked_agent_stops_it_gracefully_and_the_next_turn_starts_cold() {
    let fake = warm_fake();
    let adapter = fake.adapter();
    let chat = ConversationId::new_v7();

    turn(&adapter, first(&fake, chat)).await;
    adapter.release_warm(chat).await.unwrap();

    assert!(adapter.warm_chats().is_empty());
    assert!(fake.saved());

    turn(&adapter, second(&fake, chat)).await;

    assert_eq!(starts(&fake), 2);
}

#[tokio::test]
async fn another_session_never_borrows_the_parked_agent() {
    let fake = warm_fake();
    let adapter = fake.adapter();
    let chat = ConversationId::new_v7();

    turn(&adapter, first(&fake, chat)).await;

    let other = TurnRequest {
        conversation_id: chat,
        ..fake.resumed("two", "someone-elses")
    };

    turn(&adapter, other).await;

    assert_eq!(starts(&fake), 2);
}

#[tokio::test]
async fn a_model_the_agent_switched_mid_turn_is_not_taken_for_the_old_one() {
    let update = json!({
        "sessionUpdate": "config_option_update",
        "configOptions": [{
            "id": "model-option", "category": "model", "type": "select",
            "currentValue": "deep", "options": []
        }],
    });
    let fake = FakeAcp::new(json!({
        "model_config": { "id": "model-option", "current": "fast", "available": ["fast", "deep"] },
        "prompt": [{ "update": update }],
    }));
    let adapter = fake.adapter();
    let chat = ConversationId::new_v7();

    turn(&adapter, first(&fake, chat)).await;

    let request = TurnRequest {
        model: Some("fast".to_owned()),
        ..second(&fake, chat)
    };

    turn(&adapter, request).await;

    assert!(
        fake.methods()
            .contains(&"session/set_config_option".to_owned())
    );
}

#[tokio::test]
async fn a_turn_not_asked_to_keep_warm_leaves_nothing_parked() {
    let fake = warm_fake();
    let adapter = fake.adapter();
    let one = turn(&adapter, fake.request("one")).await;

    assert!(!one.contains(&AdapterEvent::Parked));
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn a_parked_agent_that_died_is_not_listed_and_the_next_turn_starts_cold() {
    let fake = warm_fake();
    let adapter = fake.adapter();
    let chat = ConversationId::new_v7();

    turn(&adapter, first(&fake, chat)).await;

    let pid = fake.info()["pid"].as_i64().unwrap();

    /* SAFETY: fake agent's pid from its info file */
    unsafe { libc::kill(i32::try_from(pid).unwrap(), libc::SIGKILL) };

    for _ in 0..100 {
        if adapter.warm_chats().is_empty() {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    assert!(adapter.warm_chats().is_empty());

    turn(&adapter, second(&fake, chat)).await;

    assert_eq!(starts(&fake), 2);
}
