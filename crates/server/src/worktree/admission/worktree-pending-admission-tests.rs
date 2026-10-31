use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ScriptRunId, TerminalId};
use markhor_contract::project_script::StartScriptRun;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::OpenTerminal;

use crate::adapter_select::Adapters;
use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::queue::ready::ready_conversations;
use crate::scripts::runner::ScriptRunner;
use crate::scripts::start::start_run;
use crate::terminal::open::open_terminal;
use crate::worktree::move_state::prepare;
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn unresolved_move_fences_queue_acceptance_scripts_and_terminals() {
    let world = world().await;
    let (chat, id, meta) = (world.chat, world.id, world.ctx.store.meta());
    let target = world.project.to_str().unwrap().to_owned();

    let adapters =
        Arc::new(Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap());

    world
        .ctx
        .store
        .write(move |tx| {
            let body = text_command(
                CommandId::new_v7(),
                CommandKind::QueueNext,
                "before move".into(),
            );

            accept(tx, meta, &adapters, chat, &body)?;
            prepare(tx, chat, &find_worktree(tx, id)?.unwrap(), &target)?;

            let body = text_command(
                CommandId::new_v7(),
                CommandKind::QueueNext,
                "during recovery".into(),
            );

            assert_eq!(
                accept(tx, meta, &adapters, chat, &body)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::GitBusy
            );

            assert!(ready_conversations(tx)?.is_empty());

            Ok(())
        })
        .await
        .unwrap();

    let runner = ScriptRunner::new(world.ctx.store.clone(), world._stop.subscribe());

    let script = start_run(
        &world.ctx.store,
        &runner,
        &world.ctx.folders,
        chat,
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
        chat,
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
}
