use markhor_contract::block::{Block, BlockKind, parked_reply_block_id};
use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::{INTERRUPTED_STEP_TEXT, ParkedStep};
use rusqlite::params;

use crate::attachment::test_kit::chat;
use crate::history::block_page::read_block_page;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{NewEvent, append, now};
use crate::notes::burst_close::close_open_bursts;
use crate::notes::burst_step::record_burst_step;
use crate::rebuild::projections::rebuild_projections;
use crate::run::step_scope::StepScope;
use crate::store::handle::Store;
use crate::store::open::DATABASE_FILE;

async fn page(store: &Store, owner: ConversationId) -> Vec<Block> {
    let mut blocks = read_block_page(store, owner, None, None)
        .await
        .unwrap()
        .blocks;

    blocks.sort_by_key(|block| block.ordinal);
    blocks
}

fn read(tool_id: &str) -> ParkedStep {
    ParkedStep::Call {
        tool_id: tool_id.to_owned(),
        name: "Read".to_owned(),
        input: "{}".to_owned(),
    }
}

/* one store, one chat, steps per burst */
async fn closed_after(steps: Vec<(RunId, ParkedStep)>) -> (usize, Vec<Block>) {
    let data = tempfile::tempdir().unwrap();
    let store = Store::open(&data.path().join(DATABASE_FILE)).await.unwrap();
    let (owner, meta) = (ConversationId::new_v7(), store.meta());
    let closed = store
        .write(move |tx| {
            chat(tx, owner);

            for (run_id, step) in steps {
                let scope = StepScope {
                    meta,
                    conversation_id: owner,
                    command_id: None,
                    run_id,
                };

                record_burst_step(tx, &scope, step, &[])?;
            }

            close_open_bursts(tx, meta)
        })
        .await
        .unwrap();

    (closed, page(&store, owner).await)
}

fn legacy_line(tx: &rusqlite::Connection, scope: &StepScope) {
    let block_id = parked_reply_block_id(scope.conversation_id, 1);
    let row = BlockRow {
        block_id: block_id.0.clone(),
        kind: "notice",
        text: Some("Used Bash: ls".to_owned()),
        ..BlockRow::default()
    };
    let event = Event::ConversationParkedTool {
        block_id,
        text: "Used Bash: ls".to_owned(),
    };

    insert_block(tx, scope.conversation_id, row).unwrap();

    let new = NewEvent {
        conversation_id: scope.conversation_id,
        run_id: None,
        command_id: None,
        event,
    };

    append(tx, scope.meta, &now(tx).unwrap(), new).unwrap();
}

#[tokio::test]
async fn rebuild_restores_burst_steps_and_old_used_lines() {
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join(DATABASE_FILE);
    let store = Store::open(&path).await.unwrap();
    let owner = ConversationId::new_v7();
    let scope = StepScope {
        meta: store.meta(),
        conversation_id: owner,
        command_id: None,
        run_id: RunId::new_v7(),
    };
    let call = ParkedStep::Call {
        tool_id: "t1".to_owned(),
        name: "Bash".to_owned(),
        input: r#"{"command":"ls"}"#.to_owned(),
    };

    store
        .write(move |tx| {
            chat(tx, owner);
            legacy_line(tx, &scope);
            record_burst_step(tx, &scope, call, &[])?;
            close_open_bursts(tx, scope.meta)?;

            Ok(())
        })
        .await
        .unwrap();

    let before = page(&store, owner).await;

    drop(store);
    rebuild_projections(data.path()).unwrap();

    let after = page(&Store::open(&path).await.unwrap(), owner).await;

    assert_eq!(after, before);
    assert!(matches!(&after[0].kind, BlockKind::Notice { text } if text == "Used Bash: ls"));
    assert!(matches!(
        &after[1].kind,
        BlockKind::Tool {
            is_error: Some(true),
            ..
        }
    ));
    assert_eq!(after[1].run_id, Some(scope.run_id));
}

#[tokio::test]
async fn two_bursts_keep_apart_and_only_the_open_step_closes() {
    let (first, second) = (RunId::new_v7(), RunId::new_v7());
    let done = ParkedStep::Result {
        tool_id: "t1".to_owned(),
        is_error: false,
        output: "ok".to_owned(),
        images: Vec::new(),
    };
    let steps = vec![(first, read("t1")), (first, done), (second, read("t1"))];
    let (closed, found) = closed_after(steps).await;
    let runs: Vec<_> = found.iter().map(|block| block.run_id).collect();

    assert_eq!(closed, 1);
    assert_eq!(runs, [Some(first), Some(second)]);
    assert!(matches!(
        &found[0].kind,
        BlockKind::Tool {
            is_error: Some(false),
            ..
        }
    ));
    assert!(matches!(&found[1].kind,
        BlockKind::Tool { is_error: Some(true), output_preview: Some(text), .. }
            if text == INTERRUPTED_STEP_TEXT));
}

#[tokio::test]
async fn an_open_turn_step_is_left_to_run_recovery() {
    let data = tempfile::tempdir().unwrap();
    let store = Store::open(&data.path().join(DATABASE_FILE)).await.unwrap();
    let (owner, meta) = (ConversationId::new_v7(), store.meta());
    let closed = store
        .write(move |tx| {
            chat(tx, owner);
            tx.execute(
                "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, run_id, kind,
                     tool_id, name, input_preview)
                 VALUES (?1, 1, 'tool:r:t', 'c', 'r', 'tool', 't', 'Read', '')",
                params![owner.to_string()],
            )?;

            close_open_bursts(tx, meta)
        })
        .await
        .unwrap();

    assert_eq!(closed, 0);
}
