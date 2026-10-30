use std::sync::Arc;

use markhor_contract::adapter::SessionCut;
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};
use markhor_contract::session_cut::StoredCut;

use crate::adapter_select::Adapters;
use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::queue::claim::{Claim, claim_next};
use crate::queue::claim_session::UNBOUNDED_FORK;
use crate::rewind::cut::write_cut;
use crate::schedule::test_rig::rig;
use crate::store::handle::Store;

#[tokio::test]
async fn a_chat_whose_agent_is_held_is_not_claimed_and_keeps_its_command_queued() {
    let (_dir, store, adapters, chat) = rig().await;
    let meta = store.meta();
    let command = CommandId::new_v7();

    store
        .write(move |tx| {
            let body = text_command(command, CommandKind::QueueNext, "go".to_owned());

            accept(tx, meta, &adapters, chat, &body).map(|_| ())
        })
        .await
        .unwrap();

    let held = store
        .write(move |tx| claim_next(tx, chat, RunId::new_v7(), &[Harness::Fake]))
        .await
        .unwrap();
    let status: String = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT status FROM command_states WHERE command_id = ?1",
                [command.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();

    assert!(held.is_none(), "the agent is being replaced");
    assert_eq!(status, "queued");

    let free = store
        .write(move |tx| claim_next(tx, chat, RunId::new_v7(), &[Harness::Codex]))
        .await
        .unwrap();

    assert!(free.is_some());
}

#[tokio::test]
async fn a_fork_cut_with_no_boundary_is_refused_not_run() {
    let (_dir, store, adapters, chat) = rig().await;
    let meta = store.meta();
    let command = CommandId::new_v7();
    let unbounded = StoredCut::Fork {
        source_session_id: NativeSessionId("source".to_owned()),
        cut: SessionCut {
            drops_run: None,
            keep_until: None,
            new_session_id: NativeSessionId("new".to_owned()),
            single: false,
        },
    };

    store
        .write(move |tx| {
            write_cut(tx, chat, Some(&unbounded))?;

            let body = text_command(command, CommandKind::QueueNext, "go".to_owned());

            accept(tx, meta, &adapters, chat, &body).map(|_| ())
        })
        .await
        .unwrap();

    let claim = store
        .write(move |tx| claim_next(tx, chat, RunId::new_v7(), &[]))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(claim.refusal, Some(UNBOUNDED_FORK));
}

async fn queue_and_claim(store: &Store, adapters: &Arc<Adapters>, chat: ConversationId) -> Claim {
    let meta = store.meta();
    let command = CommandId::new_v7();
    let adapters = adapters.clone();

    store
        .write(move |tx| {
            let body = text_command(command, CommandKind::QueueNext, "go".to_owned());

            accept(tx, meta, &adapters, chat, &body).map(|_| ())
        })
        .await
        .unwrap();

    store
        .write(move |tx| claim_next(tx, chat, RunId::new_v7(), &[]))
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn a_crash_before_the_session_was_recorded_never_reuses_the_attempted_id() {
    let (_dir, store, adapters, chat) = rig().await;
    let first = queue_and_claim(&store, &adapters, chat).await;
    let attempted = first.native_session_id.clone();

    /* the run died before run.started: no resume_session_id was stored */
    store
        .write(move |tx| {
            tx.execute(
                "UPDATE command_states SET status = 'failed' WHERE command_id = ?1",
                [first.command_id.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let second = queue_and_claim(&store, &adapters, chat).await;

    assert!(!second.resume);
    assert_ne!(second.native_session_id, attempted);

    let kept: i64 = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM run_dispatches WHERE native_session_id = ?1",
                [attempted.0],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();

    assert_eq!(kept, 1, "the uncertain attempt keeps its identity");
}
