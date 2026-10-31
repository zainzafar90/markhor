#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, sample_questions};
use markhor_contract::command::CommandStatus;
use markhor_contract::question::{AgentQuestion, QuestionOption, QuestionStatus};
use serde_json::{Value, json};

use support::flow::{create_conversation, send_new, wait_status};
use support::question::{answer, question_status, wait_question};
use support::server::TestServer;

/* q1 single with other; q2 multi without */
fn question_set() -> Vec<AgentQuestion> {
    let option = |label: &str| QuestionOption {
        label: label.to_owned(),
        description: String::new(),
    };

    let mut set = sample_questions();

    set.push(AgentQuestion {
        id: "q2".to_owned(),
        header: "Scope".to_owned(),
        question: "Which folders?".to_owned(),
        options: vec![option("src"), option("tests")],
        multi_select: true,
        allow_other: false,
    });

    set
}

fn item(question_id: &str, labels: &[&str], other: Option<&str>) -> Value {
    json!({ "question_id": question_id, "labels": labels, "other": other })
}

fn body(answers: Vec<Value>) -> Value {
    json!({ "action": "answer", "answers": answers })
}

#[tokio::test]
async fn answers_that_break_the_question_rules_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .question("n1", question_set())
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "validate").await;
    let question_id = wait_question(&client, conversation).await;
    let q2 = || item("q2", &["src", "tests"], None);

    let cases = [
        (
            "unknown label",
            body(vec![item("q1", &["Jest"], None), q2()]),
        ),
        (
            "missing question",
            body(vec![item("q1", &["Vitest"], None)]),
        ),
        (
            "question not asked",
            body(vec![
                item("q1", &["Vitest"], None),
                q2(),
                item("q9", &[], Some("x")),
            ]),
        ),
        (
            "other not allowed",
            body(vec![
                item("q1", &["Vitest"], None),
                item("q2", &[], Some("docs")),
            ]),
        ),
        (
            "two labels on single select",
            body(vec![item("q1", &["Vitest", "Node test"], None), q2()]),
        ),
        (
            "other too long",
            body(vec![item("q1", &[], Some(&"x".repeat(2_001))), q2()]),
        ),
        (
            "skip with answers",
            json!({ "action": "skip", "answers": [q2()] }),
        ),
        (
            "unknown action",
            json!({ "action": "maybe", "answers": [] }),
        ),
    ];

    for (name, case) in cases {
        let reply = answer(&client, question_id, &case).await;

        assert_eq!(reply.status, 400, "{name}: {}", reply.body);
        assert_eq!(reply.value()["error"], "invalid", "{name}");
    }

    assert_eq!(
        question_status(&client, conversation).await,
        QuestionStatus::Pending
    );

    assert!(adapter.answers().is_empty());

    let valid = body(vec![item("q1", &[], Some("Bun test")), q2()]);
    let reply = answer(&client, question_id, &valid).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    assert_eq!(adapter.answers().len(), 1);
}
