#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, sample_questions};
use markhor_contract::adapter::QuestionAnswer;
use markhor_contract::block::{AttentionKind, BlockKind, ConversationList, ConversationStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId, QuestionId};
use markhor_contract::question::{AnswerItem, QuestionReply, QuestionStatus};

use support::client::Client;
use support::control::queue_state;
use support::flow::{create_conversation, journal, of_type, page, send_new, wait_status};
use support::question::{answer, answered_events, pick, question_status, skip, wait_question};
use support::server::TestServer;

struct Asked {
    _dir: tempfile::TempDir,
    _server: TestServer,
    adapter: Arc<FakeAdapter>,
    client: Client,
    conversation: ConversationId,
    command: CommandId,
    question_id: QuestionId,
}

async fn asked() -> Asked {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("before")
            .question("n1", sample_questions())
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "ask me").await;
    let question_id = wait_question(&client, conversation).await;

    Asked {
        _dir: dir,
        _server: server,
        adapter,
        client,
        conversation,
        command,
        question_id,
    }
}

async fn texts(client: &Client, conversation: ConversationId) -> Vec<String> {
    page(client, conversation)
        .await
        .blocks
        .into_iter()
        .rev()
        .filter_map(|block| match block.kind {
            BlockKind::AssistantText { text } => Some(text),
            BlockKind::Question { status, .. } => Some(format!("question:{status:?}")),
            _ => None,
        })
        .collect()
}

async fn answer_and_finish(body: serde_json::Value, expected: QuestionAnswer, echo: &str) {
    let run = asked().await;
    let (client, conversation) = (&run.client, run.conversation);
    let status = match expected.skipped {
        true => QuestionStatus::Skipped,
        false => QuestionStatus::Answered,
    };

    assert_eq!(
        queue_state(client, conversation).await.0,
        ConversationStatus::NeedsAttention
    );
    assert_eq!(
        client
            .get("/v1/conversations")
            .await
            .json::<ConversationList>()
            .conversations[0]
            .attention,
        Some(AttentionKind::Question)
    );

    let reply = answer(client, run.question_id, &body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.json::<QuestionReply>().status, status);
    wait_status(client, conversation, run.command, CommandStatus::Completed).await;
    assert_eq!(run.adapter.answers(), vec![expected]);
    assert_eq!(
        texts(client, conversation).await,
        vec![
            "before".to_owned(),
            format!("question:{status:?}"),
            echo.to_owned()
        ]
    );

    let events = journal(client).await;

    assert_eq!(of_type(&events, "run.question_asked").len(), 1);
    assert_eq!(answered_events(&events), vec![(run.question_id, status)]);
    assert_eq!(
        queue_state(client, conversation).await.0,
        ConversationStatus::Idle
    );
}

#[tokio::test]
async fn an_answer_reaches_the_adapter_and_the_run_continues() {
    let expected = QuestionAnswer {
        native_id: "n1".to_owned(),
        answers: vec![AnswerItem {
            question_id: "q1".to_owned(),
            labels: vec!["Node test".to_owned()],
            other: None,
        }],
        skipped: false,
    };

    answer_and_finish(pick(&["Node test"]), expected, "answered: Node test").await;
}

#[tokio::test]
async fn a_skip_reaches_the_adapter_as_skipped() {
    let expected = QuestionAnswer {
        native_id: "n1".to_owned(),
        answers: Vec::new(),
        skipped: true,
    };

    answer_and_finish(skip(), expected, "skipped").await;
}

#[tokio::test]
async fn the_same_answer_replays_and_a_different_one_conflicts() {
    let run = asked().await;
    let client = &run.client;

    assert_eq!(
        answer(client, run.question_id, &pick(&["Vitest"]))
            .await
            .status,
        200
    );

    let again = answer(client, run.question_id, &pick(&["Vitest"])).await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(
        again.json::<QuestionReply>().status,
        QuestionStatus::Answered
    );

    for body in [pick(&["Node test"]), skip()] {
        let other = answer(client, run.question_id, &body).await;

        assert_eq!(other.status, 409, "{}", other.body);
        assert_eq!(other.value()["error"], "question_answered");
    }

    wait_status(
        client,
        run.conversation,
        run.command,
        CommandStatus::Completed,
    )
    .await;
    assert_eq!(answered_events(&journal(client).await).len(), 1);
    assert_eq!(run.adapter.answers().len(), 1);
}

#[tokio::test]
async fn an_unknown_question_is_not_found() {
    let run = asked().await;
    let unknown = answer(&run.client, QuestionId::new_v7(), &pick(&["Vitest"])).await;

    assert_eq!(unknown.status, 404, "{}", unknown.body);
    assert_eq!(unknown.value()["error"], "not_found");
    assert_eq!(
        question_status(&run.client, run.conversation).await,
        QuestionStatus::Pending
    );
}
