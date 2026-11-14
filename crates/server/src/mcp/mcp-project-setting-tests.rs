use super::*;
use crate::mcp::sessions::McpScope;
use markhor_contract::ids::{ConversationId, RunId};

#[tokio::test]
async fn an_old_scope_stays_stale_after_off_then_on() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let sessions = McpSessions::default();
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
    set_tools(&store, &sessions, project, ProjectTools::CHAT, "d1")
        .await
        .unwrap();

    let old = McpScope {
        conversation_id: ConversationId::new_v7(),
        run_id: RunId::new_v7(),
        project_id: project,
        generation: sessions.generation(project),
        session: 0,
    };

    set_tools(&store, &sessions, project, ProjectTools::NONE, "d1")
        .await
        .unwrap();
    set_tools(&store, &sessions, project, ProjectTools::CHAT, "d1")
        .await
        .unwrap();

    assert!(
        store
            .read(move |c| project_tools(c, project).map(|tools| tools.chat))
            .await
            .unwrap()
    );
    assert!(!sessions.is_current(old));
}

#[tokio::test]
async fn a_cancelled_switch_off_still_revokes_before_the_next_writer() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db")).await.unwrap();
    let sessions = McpSessions::default();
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
    set_tools(&store, &sessions, project, ProjectTools::CHAT, "d1")
        .await
        .unwrap();

    let (started, waiting) = tokio::sync::oneshot::channel();
    let (release, blocked) = std::sync::mpsc::channel();
    let writer = store.clone();
    let holding = tokio::spawn(async move {
        writer
            .write(move |_| {
                started.send(()).unwrap();
                blocked.recv().unwrap();

                Ok(())
            })
            .await
            .unwrap();
    });

    waiting.await.unwrap();

    let off = set_tools(&store, &sessions, project, ProjectTools::NONE, "d1");

    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(100), off)
            .await
            .is_err()
    );
    release.send(()).unwrap();
    holding.await.unwrap();

    for _ in 0..100 {
        if !store
            .read(move |conn| project_tools(conn, project))
            .await
            .unwrap()
            .chat
        {
            let current = sessions.clone();
            let generation = store
                .write(move |_| Ok(current.generation(project)))
                .await
                .unwrap();

            assert_eq!(generation, 1);

            return;
        }

        tokio::task::yield_now().await;
    }

    panic!("the queued switch never committed");
}

async fn flips(store: &Store) -> Vec<serde_json::Value> {
    store
        .read(|conn| {
            let mut found = conn.prepare(
                "SELECT envelope FROM journal WHERE type = 'project.agent_tools_changed' ORDER BY seq",
            )?;
            let rows = found
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;

            Ok(rows)
        })
        .await
        .unwrap()
        .into_iter()
        .map(|text| serde_json::from_str(&text).unwrap())
        .collect()
}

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

    set_tools(&store, &sessions, project, ProjectTools::NONE, "phone-1")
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
