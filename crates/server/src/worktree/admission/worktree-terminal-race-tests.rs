use std::time::Duration;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::KeepReason;

use crate::terminal::pty::Launch;
use crate::terminal::registry::OpenSpec;
use crate::worktree::guards::{live_reasons, require_idle};
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

async fn open_elsewhere(world: &crate::worktree::move_test_world::World) -> TerminalId {
    let terminal = TerminalId::new_v7();

    world
        .ctx
        .terminals
        .open(OpenSpec {
            id: terminal,
            conversation: ConversationId::new_v7(),
            owner: "test".into(),
            started_at: "now".into(),
            launch: Launch {
                shell: "/bin/sh".into(),
                args: vec!["-l".into()],
                folder: world.project.clone(),
                env: Vec::new(),
                hidden: Vec::new(),
                cols: 80,
                rows: 24,
            },
        })
        .await
        .unwrap();

    terminal
}

#[tokio::test]
async fn a_terminal_child_blocks_removal_while_its_shell_stays_elsewhere() {
    let world = world().await;
    let terminal = open_elsewhere(&world).await;
    let session = world.ctx.terminals.get(terminal).unwrap();
    let ready = world._dir.path().join("child-ready");

    session
        .input(
            "test",
            0,
            format!(
                "(cd '{}' && printf ready > '{}' && sleep 30) &\n",
                world.folder.display(),
                ready.display(),
            )
            .as_bytes(),
            || true,
        )
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !ready.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let reasons = live_reasons(&world.ctx, &record).await.unwrap();
    let cwd = crate::terminal::process_cwd::process_cwd(session.group()).unwrap();

    world.ctx.terminals.close(terminal).await.unwrap();

    assert_eq!(cwd, world.project);
    assert!(reasons.contains(&KeepReason::TerminalOpen));
    assert!(world.folder.exists());
}

#[tokio::test]
async fn an_existing_shell_blocks_the_guard_before_changing_directory() {
    let world = world().await;
    let terminal = open_elsewhere(&world).await;
    let id = world.id;
    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let guarded = require_idle(&world.ctx, &record).await;
    let session = world.ctx.terminals.get(terminal).unwrap();
    let ready = world._dir.path().join("shell-ready");

    session
        .input(
            "test",
            0,
            format!(
                "cd '{}' && printf ready > '{}'\n",
                world.folder.display(),
                ready.display(),
            )
            .as_bytes(),
            || true,
        )
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !ready.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    world.ctx.terminals.close(terminal).await.unwrap();

    assert_eq!(guarded.err().unwrap().code(), ErrorCode::RunActive);
    assert!(world.folder.exists());
    assert!(require_idle(&world.ctx, &record).await.is_ok());
}

#[path = "worktree-terminal-admission-tests.rs"]
mod admission_tests;
