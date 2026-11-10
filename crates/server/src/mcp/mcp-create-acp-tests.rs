use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_group::GroupPlacement;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, ProjectId, RunId};

use super::{Checked, Ids, Request, check, first_message};
use crate::conversation::acp::rig::{adapters, id};
use crate::mcp::sessions::McpScope;
use crate::op_error::OpError;
use crate::store::handle::Store;

fn request(harness: Harness, acp_agent: Option<AcpAgentId>) -> Request {
    Request {
        harness,
        acp_agent,
        model: None,
        effort: None,
        prompt: "go".to_owned(),
        placement: GroupPlacement::Worktree,
    }
}

async fn checked(request: Request) -> Result<Checked, OpError> {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let (parent, project) = (ConversationId::new_v7(), ProjectId::new_v7());

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at) VALUES (?1, 'p', '/tmp', 'fake', 'now', 'now')",
                [project.to_string()],
            )?;
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 'chat', '/tmp', 'default', 'x', 'now', 'fake')",
                [parent.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let scope = McpScope {
        conversation_id: parent,
        run_id: RunId::new_v7(),
        project_id: project,
        generation: 0,
        session: 0,
    };
    let ids = Ids {
        chat: ConversationId::new_v7(),
        command: CommandId::new_v7(),
    };
    let adapters = adapters();

    store
        .read(move |conn| check(conn, &adapters, scope, &request, ids, 1_800_000_000))
        .await
}

#[tokio::test]
async fn an_agent_started_chat_may_name_a_configured_acp_agent() {
    let made = checked(request(Harness::Acp, Some(id("hermes")))).await;

    assert!(matches!(made, Ok(Checked::Fresh(_))), "{:?}", made.err());
}

#[tokio::test]
async fn an_unknown_acp_agent_is_refused() {
    assert!(
        checked(request(Harness::Acp, Some(id("gemini"))))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn acp_needs_an_agent_and_an_agent_needs_acp() {
    assert!(checked(request(Harness::Acp, None)).await.is_err());
    assert!(
        checked(request(Harness::Fake, Some(id("hermes"))))
            .await
            .is_err()
    );
}

fn two_agents() -> crate::adapter_select::Adapters {
    let spec = |name: &str| markhor_adapter_acp::AcpAgentSpec {
        id: id(name),
        label: name.to_owned(),
        command: "/bin/true".into(),
        args: Vec::new(),
        env_allow: Vec::new(),
    };
    let directory = markhor_adapter_acp::AcpDirectory::new(
        vec![spec("hermes"), spec("gemini")],
        markhor_adapter_acp::Timeouts::default(),
    )
    .unwrap();
    let fake: std::sync::Arc<dyn markhor_contract::adapter::Adapter> =
        markhor_adapter_fake::FakeAdapter::new(markhor_adapter_fake::Barriers::new());

    crate::adapter_select::Adapters::new(vec![(Harness::Fake, fake)])
        .unwrap()
        .with_acp(std::sync::Arc::new(directory))
        .unwrap()
}

#[tokio::test]
async fn a_replay_naming_another_acp_agent_is_a_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let (parent, project) = (ConversationId::new_v7(), ProjectId::new_v7());
    let ids = Ids {
        chat: ConversationId::new_v7(),
        command: CommandId::new_v7(),
    };
    let fingerprint =
        first_message(&request(Harness::Acp, Some(id("hermes"))), ids).fingerprint(ids.chat);

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at) VALUES (?1, 'p', '/tmp', 'fake', 'now', 'now')",
                [project.to_string()],
            )?;
            for (chat, harness, acp) in [(parent, "fake", None), (ids.chat, "acp", Some("hermes"))]
            {
                tx.execute(
                    "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                         native_session_id, last_activity_at, harness, acp_agent)
                     VALUES (?1, 'chat', '/tmp', 'default', 'x', 'now', ?2, ?3)",
                    rusqlite::params![chat.to_string(), harness, acp],
                )?;
            }
            tx.execute(
                "INSERT INTO agent_creations (result_id, parent_conversation_id, kind, created_at)
                 VALUES (?1, ?2, 'chat', 1)",
                [ids.chat.to_string(), parent.to_string()],
            )?;
            tx.execute(
                "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
                 VALUES (1, 0, ?1, 'conversation.created', '{\"data\":{\"subagents\":\"off\"}}')",
                [ids.chat.to_string()],
            )?;
            tx.execute(
                "INSERT INTO receipts (command_id, conversation_id, kind, fingerprint, text,
                     queue_position, seq, revision, accepted_at, harness, snapshot_model, cwd)
                 VALUES (?1, ?2, 'queue_next', ?3, 'go', 0, 1, 1, 'now', 'acp', 'default', '/tmp')",
                rusqlite::params![ids.command.to_string(), ids.chat.to_string(), fingerprint],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let scope = McpScope {
        conversation_id: parent,
        run_id: RunId::new_v7(),
        project_id: project,
        generation: 0,
        session: 0,
    };
    let (adapters, same, other) = (
        two_agents(),
        request(Harness::Acp, Some(id("hermes"))),
        request(Harness::Acp, Some(id("gemini"))),
    );
    let (replay, conflict) = store
        .read(move |conn| {
            Ok((
                check(conn, &adapters, scope, &same, ids, 1_800_000_000),
                check(conn, &adapters, scope, &other, ids, 1_800_000_000),
            ))
        })
        .await
        .unwrap();

    assert!(matches!(replay, Ok(Checked::Replay)), "{:?}", replay.err());
    assert!(conflict.is_err());
}
