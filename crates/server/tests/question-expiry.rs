#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, sample_questions};
use markhor_contract::block::ConversationStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::question::{QuestionReply, QuestionStatus};

use support::control::queue_state;
use support::flow::{create_conversation, journal, send_new, wait_status};
use support::question::{answer, answered_events, pick, question_status, wait_question};
use support::server::TestServer;

#[tokio::test]
async fn two_devices_answer_at_once_and_exactly_one_wins() {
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
    let command = send_new(&client, conversation, "race").await;
    let question_id = wait_question(&client, conversation).await;
    let (first, second) = (pick(&["Vitest"]), pick(&["Node test"]));
    let (vitest, node) = tokio::join!(
        answer(&client, question_id, &first),
        answer(&client, question_id, &second)
    );
    let (winner, loser, label) = match vitest.status {
        200 => (vitest, node, "Vitest"),
        _ => (node, vitest, "Node test"),
    };

    assert_eq!(winner.status, 200, "{}", winner.body);
    assert_eq!(loser.status, 409, "{}", loser.body);
    assert_eq!(loser.value()["error"], "question_answered");
    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    assert_eq!(
        winner.json::<QuestionReply>().status,
        QuestionStatus::Answered
    );
    assert_eq!(
        answered_events(&journal(&client).await),
        vec![(question_id, QuestionStatus::Answered)]
    );

    let received = adapter.answers();

    assert_eq!(received.len(), 1);
    assert_eq!(received[0].answers[0].labels, vec![label.to_owned()]);
}

#[tokio::test]
async fn a_run_that_ends_while_asking_expires_the_question() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .question_unanswered("n1", sample_questions())
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "ends early").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let question_id = wait_question(&client, conversation).await;

    assert_eq!(
        question_status(&client, conversation).await,
        QuestionStatus::Expired
    );
    assert_eq!(
        queue_state(&client, conversation).await.0,
        ConversationStatus::Idle
    );

    let late = answer(&client, question_id, &pick(&["Vitest"])).await;

    assert_eq!(late.status, 409, "{}", late.body);
    assert_eq!(late.value()["error"], "question_answered");
    assert_eq!(
        answered_events(&journal(&client).await),
        vec![(question_id, QuestionStatus::Expired)]
    );
    assert!(adapter.answers().is_empty());
}

#[tokio::test]
async fn an_answer_after_the_adapter_left_expires() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .question_unanswered("n1", sample_questions())
            .drop_answers()
            .hang(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "adapter leaves").await;
    let question_id = wait_question(&client, conversation).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let reply = answer(&client, question_id, &pick(&["Vitest"])).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        reply.json::<QuestionReply>().status,
        QuestionStatus::Expired
    );
    assert_eq!(
        question_status(&client, conversation).await,
        QuestionStatus::Expired
    );
    assert_eq!(
        answered_events(&journal(&client).await),
        vec![
            (question_id, QuestionStatus::Answered),
            (question_id, QuestionStatus::Expired)
        ]
    );
    assert_eq!(
        answer(&client, question_id, &pick(&["Vitest"]))
            .await
            .status,
        409
    );
}
