#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::bookmark::block_id;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick_fresh, say, start};
use support::rewind::{fork, rewind, shown};

#[tokio::test]
async fn rewinding_an_older_turn_cuts_the_session_that_turn_ran_in() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let second = say(&client, chat, "two").await;

    assert_eq!(pick_fresh(&client, chat, "claude").await.status, 200);
    say(&client, chat, "three").await;

    let starts = agents.claude.starts();
    let (older, dropped) = (starts[0].native_session_id.clone(), starts[1].run_id);
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let next = send_new(&client, chat, "after the cut").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let forked = agents.claude.starts().pop().unwrap();

    assert_eq!(forked.native_session_id, older);
    assert_eq!(forked.cut.unwrap().drops_run, Some(dropped));
    server.stop();
}

#[tokio::test]
async fn forking_an_older_turn_forks_the_session_that_turn_ran_in() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = say(&client, chat, "one").await;

    assert_eq!(pick_fresh(&client, chat, "claude").await.status, 200);
    say(&client, chat, "two").await;

    let starts = agents.claude.starts();
    let (older, newer) = (&starts[0], &starts[1]);

    assert_ne!(older.native_session_id, newer.native_session_id);

    let copy = ConversationId::new_v7();
    let reply = fork(&client, chat, copy, &block_id(first)).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let forked = agents.claude.starts().pop().unwrap();
    let cut = forked.cut.unwrap();

    assert_eq!(forked.native_session_id, older.native_session_id);
    assert_eq!(cut.drops_run, None, "the later run is in another session");
    server.stop();
}
