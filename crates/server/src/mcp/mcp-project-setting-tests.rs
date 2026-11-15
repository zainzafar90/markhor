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

    let on_generation = sessions.generation(project);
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

            assert_eq!(generation, on_generation + 1);

            return;
        }

        tokio::task::yield_now().await;
    }

    panic!("the queued switch never committed");
}

#[tokio::test]
async fn a_flip_ends_old_tokens_before_it_commits() {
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

    let old = McpScope {
        conversation_id: ConversationId::new_v7(),
        run_id: RunId::new_v7(),
        project_id: project,
        generation: sessions.generation(project),
        session: 0,
    };
    let current_at_commit = std::sync::Arc::new(std::sync::Mutex::new(None));
    let seen = current_at_commit.clone();
    let watched = sessions.clone();
    let mut conn = Connection::open(dir.path().join("db")).unwrap();

    conn.commit_hook(Some(move || {
        *seen.lock().unwrap() = Some(watched.is_current(old));

        false
    }));

    let tx = conn.transaction().unwrap();

    flip_tools(
        &tx,
        &sessions,
        store.meta(),
        project,
        ProjectTools::CHAT,
        "d1",
    )
    .unwrap();
    tx.commit().unwrap();

    assert_eq!(*current_at_commit.lock().unwrap(), Some(false));
}
