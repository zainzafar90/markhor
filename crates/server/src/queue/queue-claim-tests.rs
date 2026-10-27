use zenro_contract::command::CommandKind;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, RunId};

use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::queue::claim::claim_next;
use crate::schedule::test_rig::rig;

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
