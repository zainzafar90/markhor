use super::*;
use crate::mcp::sessions::McpScope;
use markhor_contract::ids::{ConversationId, RunId};

async fn store_with_project() -> (tempfile::TempDir, Store, ProjectId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let project = ProjectId::new_v7();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness,
                     created_at, last_active_at) VALUES (?1, 'p', '/tmp', 'fake', 'now', 'now')",
                [project.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, store, project)
}

#[tokio::test]
async fn a_project_loads_only_our_server_until_a_person_turns_own_servers_on() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    assert!(
        !store
            .read(move |c| project_tools(c, project))
            .await
            .unwrap()
            .own_mcp
    );

    set_tools(&store, &sessions, project, ProjectTools::BOTH, "d1")
        .await
        .unwrap();
    assert!(
        !store
            .read(move |c| project_tools(c, project))
            .await
            .unwrap()
            .own_mcp
    );

    set_tools(&store, &sessions, project, ProjectTools::OWN, "d1")
        .await
        .unwrap();
    assert_eq!(
        store
            .read(move |c| project_tools(c, project))
            .await
            .unwrap(),
        ProjectTools::OWN
    );
}

#[tokio::test]
async fn flipping_own_servers_revokes_tokens_so_a_parked_agent_starts_fresh() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();
    let scope = McpScope {
        conversation_id: ConversationId::new_v7(),
        run_id: RunId::new_v7(),
        project_id: project,
        generation: sessions.generation(project),
        session: 0,
    };

    set_tools(&store, &sessions, project, ProjectTools::OWN, "d1")
        .await
        .unwrap();
    assert!(!sessions.is_current(scope));
}

#[tokio::test]
async fn flipping_own_servers_is_journaled() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    set_tools(&store, &sessions, project, ProjectTools::OWN, "d1")
        .await
        .unwrap();

    let text: String = store
        .read(|conn| {
            Ok(conn.query_row(
                "SELECT envelope FROM journal WHERE type = 'project.agent_tools_changed'",
                [],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    let seen: serde_json::Value = serde_json::from_str(&text).unwrap();

    assert_eq!(seen["data"]["own_mcp"], true);
}
