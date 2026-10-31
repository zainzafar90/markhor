use std::time::Duration;

use markhor_contract::ids::{ScriptRunId, TerminalId};
use markhor_contract::project_script::StartScriptRun;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::OpenTerminal;
use markhor_contract::worktree_edit::RenameBranch;

use crate::scripts::start::start_run;
use crate::terminal::open::open_terminal;
use crate::worktree::move_local::move_to_local;
use crate::worktree::move_test_world::world;
use crate::worktree::rename::rename_branch;

#[tokio::test]
async fn script_and_terminal_cannot_start_while_a_move_holds_the_folder() {
    let world = world().await;

    let runner =
        crate::scripts::runner::ScriptRunner::new(world.ctx.store.clone(), world._stop.subscribe());

    let guard = world
        .ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();

    let script = start_run(
        &world.ctx.store,
        &runner,
        &world.ctx.folders,
        world.chat,
        StartScriptRun {
            run_id: ScriptRunId::new_v7(),
            name: "dev".into(),
        },
    )
    .await;

    let terminal = open_terminal(
        &world.ctx.terminals,
        &world.ctx.store,
        &world.ctx.folders,
        world.chat,
        "owner",
        OpenTerminal {
            terminal_id: TerminalId::new_v7(),
            cols: 80,
            rows: 24,
        },
    )
    .await;

    assert_eq!(script.err().unwrap().code(), ErrorCode::GitBusy);
    assert_eq!(terminal.err().unwrap().code(), ErrorCode::GitBusy);
    assert!(world.ctx.terminals.live_conversations().is_empty());
    drop(guard);
}

#[tokio::test]
async fn a_running_script_blocks_move_and_rename_before_filesystem_changes() {
    let world = world().await;
    let chat = world.chat;

    world.ctx.store.write(move |tx| {
        tx.execute("INSERT INTO script_runs (run_id, conversation_id, name, command, trigger, status, started_at) VALUES ('run', ?1, 'dev', 'sleep', 'manual', 'running', 'now')", [chat.to_string()])?;

        Ok(())
    }).await.unwrap();

    assert_eq!(
        move_to_local(&world.ctx, chat).await.err().unwrap().code(),
        ErrorCode::RunActive
    );

    assert_eq!(
        rename_branch(
            &world.ctx,
            world.id,
            RenameBranch {
                branch: "unsafe".into()
            }
        )
        .await
        .err()
        .unwrap()
        .code(),
        ErrorCode::RunActive
    );

    assert!(world.folder.is_dir());
}
