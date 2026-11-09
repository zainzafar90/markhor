use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_group::GroupPlacement;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, ProjectId, RunId};

use super::{Checked, Ids, Request, check};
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
