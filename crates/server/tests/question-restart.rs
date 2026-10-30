#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, QUESTION_DIRECTIVE, Script, sample_questions};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId, QuestionId};
use markhor_contract::question::QuestionStatus;

use support::binary::spawn_markhor;
use support::client::Client;
use support::control::starts_of;
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::question::{answer, answered_events, pick, question_status, wait_question};
use support::server::TestServer;

/* after a restart: expired, unknown, never resent */
async fn assert_recovered(
    client: &Client,
    conversation: ConversationId,
    command: CommandId,
    question_id: QuestionId,
) {
    assert_eq!(
        command_status(client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );
    assert_eq!(
        question_status(client, conversation).await,
        QuestionStatus::Expired
    );

    let events = journal(client).await;

    assert_eq!(
        answered_events(&events),
        vec![(question_id, QuestionStatus::Expired)]
    );
    assert_eq!(for_command(&events, "run.started", command), 1);
    assert_eq!(for_command(&events, "run.question_asked", command), 1);
    assert_eq!(for_command(&events, "run.dispatch_unknown", command), 1);

    let late = answer(client, question_id, &pick(&["Vitest"])).await;

    assert_eq!(late.status, 409, "{}", late.body);
}

#[tokio::test]
async fn an_in_process_crash_expires_the_pending_question_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .question("n1", sample_questions())
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "pending at crash").await;
    let question_id = wait_question(&client, conversation).await;

    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());

    assert_recovered(&server.client(), conversation, command, question_id).await;
    assert_eq!(starts_of(&adapter, "pending at crash"), 1);
    assert!(adapter.answers().is_empty());
}

#[tokio::test]
async fn kill_9_with_a_pending_question_expires_it_after_boot() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = spawn_markhor(dir.path()).await;
    let client = first.client.clone();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &format!("{QUESTION_DIRECTIVE} go")).await;
    let question_id = wait_question(&client, conversation).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    first.child.kill().await.unwrap();

    let second = spawn_markhor(dir.path()).await;

    assert_recovered(&second.client, conversation, command, question_id).await;
}
