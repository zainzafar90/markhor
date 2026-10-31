use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionOption};
use serde_json::{Value, json};

use super::{form_fields, questions};
use crate::form_answer::reply_body;

fn sample() -> Value {
    json!([
        {
            "type": "string", "key": "db", "title": "Database", "description": "Which one?",
            "options": [
                { "value": "pg", "label": "Postgres", "description": "Relational" },
                { "value": "sqlite", "label": "SQLite" }
            ],
            "custom": true
        },
        { "type": "multiselect", "key": "langs", "title": "Languages",
          "options": [{ "value": "rs", "label": "Rust" }, { "value": "ts", "label": "TS" }] },
        { "type": "string", "key": "name", "placeholder": "x" }
    ])
}

fn item(question: &str, labels: &[&str], other: Option<&str>) -> AnswerItem {
    AnswerItem {
        question_id: question.to_owned(),
        labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        other: other.map(str::to_owned),
    }
}

fn option(label: &str, description: &str) -> QuestionOption {
    QuestionOption {
        label: label.to_owned(),
        description: description.to_owned(),
    }
}

#[test]
fn fields_map_to_questions() {
    let fields = form_fields("Setup", &sample()).unwrap();

    assert_eq!(
        questions(&fields),
        [
            AgentQuestion {
                id: "db".into(),
                header: "Database".into(),
                question: "Which one?".into(),
                options: vec![option("Postgres", "Relational"), option("SQLite", "")],
                multi_select: false,
                allow_other: true,
            },
            AgentQuestion {
                id: "langs".into(),
                header: "Languages".into(),
                question: "Languages".into(),
                options: vec![option("Rust", ""), option("TS", "")],
                multi_select: true,
                allow_other: false,
            },
            AgentQuestion {
                id: "name".into(),
                header: "Setup".into(),
                question: "Setup".into(),
                options: Vec::new(),
                multi_select: false,
                allow_other: true,
            },
        ]
    );
}

#[test]
fn fields_markhor_cannot_show_are_unsupported() {
    let unsupported = [
        json!([]),
        json!([{ "type": "boolean", "key": "ok" }]),
        json!([{ "type": "number", "key": "n" }]),
        json!([{ "type": "integer", "key": "n" }]),
        json!([{ "type": "external", "key": "e", "url": "https://x" }]),
        json!([{ "type": "string", "key": "a", "hidden": true }]),
        json!([{ "type": "string", "key": "a", "when": [{ "key": "b", "op": "eq", "value": "x" }] }]),
        json!([{ "type": "string", "key": "a" }, { "type": "string", "key": "a" }]),
        json!([{ "type": "string", "key": "a", "options": [
            { "value": "1", "label": "Same" }, { "value": "2", "label": "Same" }
        ] }]),
        json!([{ "type": "string" }]),
        json!("not a list"),
    ];

    for fields in unsupported {
        assert_eq!(form_fields("T", &fields), None, "{fields}");
    }
}

#[test]
fn answers_become_option_values() {
    let fields = form_fields("Setup", &sample()).unwrap();

    let answers = [
        item("db", &["Postgres"], None),
        item("langs", &["Rust", "TS"], None),
        item("name", &[], Some("markhor")),
    ];

    assert_eq!(
        reply_body(&fields, &answers).unwrap(),
        json!({ "answer": { "db": "pg", "langs": ["rs", "ts"], "name": "markhor" } })
    );
}

#[test]
fn other_text_and_empty_answers() {
    let fields = form_fields("Setup", &sample()).unwrap();
    let answers = [item("db", &[], Some("MySQL")), item("langs", &[], None)];

    assert_eq!(
        reply_body(&fields, &answers).unwrap(),
        json!({ "answer": { "db": "MySQL" } })
    );
}

#[test]
fn answers_that_do_not_fit_are_errors() {
    let fields = form_fields("Setup", &sample()).unwrap();

    let wrong = [
        item("nope", &["Postgres"], None),
        item("db", &["MySQL"], None),
        item("db", &["Postgres", "SQLite"], None),
        item("langs", &[], Some("Go")),
        item("name", &["x"], None),
    ];

    for answer in wrong {
        assert!(
            reply_body(&fields, std::slice::from_ref(&answer)).is_err(),
            "{answer:?}"
        );
    }
}
