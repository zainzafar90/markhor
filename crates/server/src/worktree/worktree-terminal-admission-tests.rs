use std::time::Duration;

use markhor_contract::ids::TerminalId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::OpenTerminal;

use crate::terminal::open::open_terminal;
use crate::worktree::move_test_world::world;

#[tokio::test]
async fn a_new_shell_elsewhere_is_refused_while_a_worktree_is_locked() {
    let world = world().await;
    let chat = world.chat;
    let elsewhere = world._dir.path().join("elsewhere");

    std::fs::create_dir(&elsewhere).unwrap();

    let elsewhere = elsewhere.to_str().unwrap().to_owned();

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "UPDATE conversations SET cwd = ?1, project_id = NULL
            WHERE conversation_id = ?2",
                rusqlite::params![elsewhere, chat.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let held = world
        .ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let terminal = TerminalId::new_v7();
    let opened = open_terminal(
        &world.ctx.terminals,
        &world.ctx.store,
        &world.ctx.folders,
        chat,
        "test",
        OpenTerminal {
            terminal_id: terminal,
            cols: 80,
            rows: 24,
        },
    )
    .await;

    if opened.is_ok() {
        world.ctx.terminals.close(terminal).await.unwrap();
    }

    drop(held);
    assert_eq!(opened.err().unwrap().code(), ErrorCode::GitBusy);
    assert!(world.ctx.terminals.live_conversations().is_empty());

    open_terminal(
        &world.ctx.terminals,
        &world.ctx.store,
        &world.ctx.folders,
        chat,
        "test",
        OpenTerminal {
            terminal_id: terminal,
            cols: 80,
            rows: 24,
        },
    )
    .await
    .unwrap();
    world.ctx.terminals.close(terminal).await.unwrap();
}
