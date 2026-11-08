use super::*;
use crate::conversation::new_chat::{NewChat, insert};
use crate::store::handle::Store;

#[tokio::test]
async fn create_replays_its_original_agent_after_a_switch() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let meta = store.meta();
    let body: CreateConversation = serde_json::from_value(serde_json::json!({
        "conversation_id": ConversationId::new_v7(), "harness": "fake"
    }))
    .unwrap();

    store
        .write(move |tx| {
            let stored = Stored {
                title: "chat".into(),
                cwd: "/tmp".into(),
                default_model: "default".into(),
                harness: Harness::Fake,
                project_id: None,
                worktree_id: None,
                subagents: Subagents::On,
                acp_agent: None,
                account_id: None,
            };

            insert(tx, meta, &NewChat::from(&body), &stored, "now")?;
            tx.execute(
                "UPDATE conversations SET harness = 'codex', subagents = 'off'",
                [],
            )?;

            let replayed = replay(tx, meta, &body, Harness::Fake)?.unwrap();

            assert!(replayed.replayed);
            assert_eq!(replayed.harness, Harness::Codex);

            let different = CreateConversation {
                harness: Some(Harness::Codex),
                ..body
            };

            assert!(replay(tx, meta, &different, Harness::Codex).is_err());

            Ok(())
        })
        .await
        .unwrap();
}
