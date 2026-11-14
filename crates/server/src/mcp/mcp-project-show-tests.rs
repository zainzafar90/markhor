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

fn scope_of(sessions: &McpSessions, project: ProjectId) -> McpScope {
    McpScope {
        conversation_id: ConversationId::new_v7(),
        run_id: RunId::new_v7(),
        project_id: project,
        generation: sessions.generation(project),
        session: 0,
    }
}

async fn flips(store: &Store) -> Vec<serde_json::Value> {
    store
        .read(|conn| {
            let mut found = conn.prepare(
                "SELECT envelope FROM journal WHERE type = 'project.agent_tools_changed' ORDER BY seq",
            )?;

            Ok(found
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?)
        })
        .await
        .unwrap()
        .into_iter()
        .map(|text| serde_json::from_str(&text).unwrap())
        .collect()
}

#[tokio::test]
async fn a_new_project_has_show_on_and_the_chat_switch_off() {
    let (_dir, store, project) = store_with_project().await;

    assert_eq!(
        store
            .read(move |c| project_tools(c, project))
            .await
            .unwrap(),
        ProjectTools::DEFAULT
    );
}

#[tokio::test]
async fn flipping_show_is_journaled_with_both_flags_and_each_switch_is_kept() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    set_tools(&store, &sessions, project, ProjectTools::CHAT, "d1")
        .await
        .unwrap();
    set_tools(&store, &sessions, project, ProjectTools::BOTH, "d2")
        .await
        .unwrap();

    let seen = flips(&store).await;

    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1]["data"]["enabled"], true);
    assert_eq!(seen[1]["data"]["show"], true);
    assert_eq!(seen[1]["data"]["device"], "d2");
    assert_eq!(
        store
            .read(move |c| project_tools(c, project))
            .await
            .unwrap(),
        ProjectTools::BOTH
    );
}

#[tokio::test]
async fn flipping_either_switch_either_way_revokes_tokens() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();
    let steps = [
        ProjectTools::CHAT,
        ProjectTools::BOTH,
        ProjectTools::SHOW,
        ProjectTools::NONE,
        ProjectTools::CHAT,
    ];

    for next in steps {
        let scope = scope_of(&sessions, project);

        set_tools(&store, &sessions, project, next, "d1")
            .await
            .unwrap();
        assert!(!sessions.is_current(scope), "{next:?} kept old tokens");
    }

    let scope = scope_of(&sessions, project);

    set_tools(&store, &sessions, project, ProjectTools::CHAT, "d1")
        .await
        .unwrap();
    assert!(sessions.is_current(scope));
}

#[tokio::test]
async fn turning_the_chat_switch_off_while_show_stays_on_also_revokes() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    set_tools(&store, &sessions, project, ProjectTools::BOTH, "d1")
        .await
        .unwrap();

    let scope = scope_of(&sessions, project);

    set_tools(&store, &sessions, project, ProjectTools::SHOW, "d1")
        .await
        .unwrap();
    assert!(!sessions.is_current(scope));
}

#[tokio::test]
async fn a_flip_is_journaled_with_the_device_that_made_it() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    set_tools(&store, &sessions, project, ProjectTools::CHAT, "phone-1")
        .await
        .unwrap();
    set_tools(&store, &sessions, project, ProjectTools::NONE, "mac-2")
        .await
        .unwrap();

    let seen = flips(&store).await;

    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0]["data"]["enabled"], true);
    assert_eq!(seen[0]["data"]["device"], "phone-1");
    assert_eq!(seen[1]["data"]["enabled"], false);
    assert_eq!(seen[1]["data"]["device"], "mac-2");
    assert!(seen[1]["conversation_id"].is_null());
}

#[tokio::test]
async fn setting_the_value_it_already_has_journals_nothing() {
    let (_dir, store, project) = store_with_project().await;
    let sessions = McpSessions::default();

    set_tools(&store, &sessions, project, ProjectTools::DEFAULT, "phone-1")
        .await
        .unwrap();
    set_tools(&store, &sessions, project, ProjectTools::CHAT, "phone-1")
        .await
        .unwrap();
    set_tools(&store, &sessions, project, ProjectTools::CHAT, "phone-1")
        .await
        .unwrap();

    assert_eq!(flips(&store).await.len(), 1);
}
