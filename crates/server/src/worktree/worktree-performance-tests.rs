#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{WorktreeFacts, WorktreeKind};
use rusqlite::params;

use crate::worktree::add::{AddRequest, add_worktree};
use crate::worktree::config::WorktreeConfig;
use crate::worktree::list::list_worktrees;
use crate::worktree::move_test_world::{World, git, world};
use crate::worktree::row::{find_worktree, insert_worktree};

pub(super) async fn create(world: &World, project_id: ProjectId) -> Duration {
    let started = Instant::now();
    let chat = ConversationId::new_v7();
    let added = add_worktree(AddRequest {
        project: &world.project,
        project_id,
        conversation_id: chat,
        title: None,
        base: None,
        config: &WorktreeConfig::default(),
        copy_paths: &[],
    })
    .await
    .unwrap();
    let facts = WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id,
        kind: WorktreeKind::Folder,
        path: added.folder,
        branch: added.branch,
        base_branch: added.base_branch,
        base_commit: added.base_commit,
    };

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness, project_id)
             VALUES (?1, 'perf', ?2, 'default', ?1, '2026-10-29', 'fake', ?3)",
                params![chat.to_string(), facts.path, project_id.to_string()],
            )?;

            insert_worktree(tx, chat, &facts, "2026-10-29")
        })
        .await
        .unwrap();

    started.elapsed()
}

#[tokio::test]
#[ignore = "measures 20 real worktrees with 500 MB each"]
async fn worktree_performance_medium_repo_meets_spec_budgets() {
    let world = world().await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let payload = vec![b'x'; 100_000];

    for folder in 0..50 {
        let sub = world.project.join(format!("src/mod{folder}"));

        std::fs::create_dir_all(&sub).unwrap();

        for file in 0..100 {
            std::fs::write(sub.join(format!("f{file}.txt")), &payload).unwrap();
        }
    }

    git(&world.project, &["add", "-A"]);
    git(&world.project, &["commit", "-qm", "5000 files and 500 MB"]);
    git(&world.folder, &["reset", "--hard", "main"]);

    let mut slowest = Duration::ZERO;

    for _ in 0..19 {
        slowest = slowest.max(create(&world, record.project_id).await);
    }

    let started = Instant::now();
    let first = list_worktrees(&world.ctx, Some(record.project_id))
        .await
        .unwrap();
    let cold = started.elapsed();

    assert!(
        first
            .worktrees
            .iter()
            .all(|row| row.uncommitted.is_none() && row.unpushed.is_none())
    );

    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let list = list_worktrees(&world.ctx, Some(record.project_id))
                .await
                .unwrap();

            if list
                .worktrees
                .iter()
                .all(|row| row.uncommitted.is_some() && row.unpushed.is_some())
            {
                break;
            }

            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();

    let started = Instant::now();
    let second = list_worktrees(&world.ctx, Some(record.project_id))
        .await
        .unwrap();
    let warm = started.elapsed();

    println!(
        "WORKTREE_PERF files=5000 checkout_bytes=500000000 worktrees=20 create={slowest:?} cold={cold:?} warm={warm:?}"
    );

    assert_eq!(first.worktrees.len(), 20);
    assert_eq!(second.worktrees.len(), 20);
    assert!(
        second
            .worktrees
            .iter()
            .all(|row| row.uncommitted == Some(0) && row.unpushed == Some(0))
    );
    assert!(slowest < Duration::from_secs(2), "create {slowest:?}");
    assert!(cold < Duration::from_millis(400), "cold {cold:?}");
    assert!(warm < Duration::from_millis(100), "warm {warm:?}");
}
