#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use support::accounts::{added, pick_account, say as say_on, start as start_accounts};
use support::bookmark::block_id;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick, say, start};
use support::rewind::{fork, rewind, shown};

#[tokio::test]
async fn a_fork_of_a_turn_with_hidden_later_turns_names_every_later_run_as_its_end() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();

    let first = say(&client, chat, "one").await;

    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;

    let third = say(&client, chat, "three").await;
    let expected = shown(&client, chat).await;

    assert_eq!(
        rewind(
            &client,
            chat,
            CommandId::new_v7(),
            &block_id(third),
            expected,
            None
        )
        .await
        .status,
        200
    );

    let copy = ConversationId::new_v7();

    assert_eq!(
        fork(&client, chat, copy, &block_id(first)).await.status,
        201
    );

    let asked = agents.claude.cuts.tails();
    let run_one = agents.claude.starts()[0].run_id;
    let run_two = agents.codex.starts()[0].run_id;
    let run_three = agents.claude.starts()[1].run_id;

    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].run_id, run_one);
    assert_eq!(asked[0].later_runs, vec![run_two, run_three]);
    server.stop();
}

#[tokio::test]
async fn a_fork_reads_the_history_of_the_account_the_turn_ran_on() {
    let dir = tempfile::tempdir().unwrap();
    let world = start_accounts(dir.path());
    let client = world.server.client();
    let work = added(&client, "claude", "Work").await;
    let personal = added(&client, "claude", "Personal").await;
    let chat = create_conversation(&client).await;

    assert_eq!(
        pick_account(&client, chat, "claude", work["account_id"].as_str())
            .await
            .status,
        200
    );
    let first = send_new(&client, chat, "on work").await;

    wait_status(&client, chat, first, CommandStatus::Completed).await;
    assert_eq!(
        pick_account(&client, chat, "claude", personal["account_id"].as_str())
            .await
            .status,
        200
    );
    say_on(&client, chat, "on personal").await;

    let copy = ConversationId::new_v7();

    assert_eq!(
        fork(&client, chat, copy, &block_id(first)).await.status,
        201
    );
    let asked = world.claude.cuts.tails();

    assert_eq!(asked[0].run_id, world.claude.starts()[0].run_id);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].config_dir,
        Some(PathBuf::from(work["folder"].as_str().unwrap()))
    );
    world.server.stop();
}
