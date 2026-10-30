use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionOption};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::null_default::null_default;

#[derive(Deserialize)]
struct AskInput {
    questions: Vec<AskQuestion>,
}

#[derive(Deserialize)]
struct AskQuestion {
    question: String,
    header: String,
    options: Vec<AskOption>,
    #[serde(default, rename = "multiSelect", deserialize_with = "null_default")]
    multi_select: bool,
}

#[derive(Deserialize)]
struct AskOption {
    label: String,
    #[serde(default, deserialize_with = "null_default")]
    description: String,
}

/* None: not AskUserQuestion's shape, so decline */
pub fn parse_questions(input: &Value) -> Option<Vec<AgentQuestion>> {
    let parsed = AskInput::deserialize(input).ok()?;

    if parsed.questions.is_empty() {
        return None;
    }

    let questions = parsed
        .questions
        .into_iter()
        .enumerate()
        .map(|(index, ask)| AgentQuestion {
            id: format!("q{}", index + 1),
            header: ask.header,
            question: ask.question,
            options: ask
                .options
                .into_iter()
                .map(|option| QuestionOption {
                    label: option.label,
                    description: option.description,
                })
                .collect(),
            multi_select: ask.multi_select,
            allow_other: true,
        })
        .collect();

    Some(questions)
}

/* Claude reads answers keyed by question text, ", "-joined */
pub fn answered_input(input: Value, questions: &[AgentQuestion], answers: &[AnswerItem]) -> Value {
    let mut updated = match input {
        Value::Object(map) => map,
        _ => Map::new(),
    };

    let mut by_question = Map::new();

    for question in questions {
        let Some(answer) = answers.iter().find(|item| item.question_id == question.id) else {
            continue;
        };

        by_question.insert(question.question.clone(), Value::String(joined(answer)));
    }

    updated.insert("answers".to_owned(), Value::Object(by_question));

    Value::Object(updated)
}

fn joined(answer: &AnswerItem) -> String {
    let other = answer
        .other
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());

    answer
        .labels
        .iter()
        .map(String::as_str)
        .chain(other)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(question_id: &str, labels: &[&str], other: Option<&str>) -> AnswerItem {
        AnswerItem {
            question_id: question_id.to_owned(),
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            other: other.map(str::to_owned),
        }
    }

    #[test]
    fn claude_questions_map_with_ids_in_order() {
        let input = json!({ "questions": [
            { "question": "Pick?", "header": "Pick", "options": [{ "label": "A", "description": "first" }] },
            { "question": "Many?", "header": "Many", "options": [{ "label": "B" }], "multiSelect": true },
        ]});

        let questions = parse_questions(&input).unwrap();

        assert_eq!(questions[0].id, "q1");
        assert_eq!(questions[0].options[0].description, "first");
        assert!(!questions[0].multi_select);
        assert_eq!(questions[1].id, "q2");
        assert_eq!(questions[1].options[0].description, "");
        assert!(questions[1].multi_select);
        assert!(questions.iter().all(|question| question.allow_other));
    }

    #[test]
    fn other_shapes_are_not_questions() {
        for input in [
            json!({ "command": "ls" }),
            json!({ "questions": [] }),
            json!({ "questions": [{ "question": "Which?", "options": [{ "label": "A" }] }] }),
            json!({ "questions": [{ "question": "Which?", "header": "H", "options": ["A"] }] }),
        ] {
            assert!(parse_questions(&input).is_none(), "{input}");
        }
    }

    #[test]
    fn answers_join_labels_then_other_and_skip_blank_other() {
        let input = json!({ "questions": [
            { "question": "One?", "header": "1", "options": [] },
            { "question": "Two?", "header": "2", "options": [] },
            { "question": "Three?", "header": "3", "options": [] },
        ]});

        let questions = parse_questions(&input).unwrap();

        let answers = [
            item("q1", &["A", "B"], Some(" ")),
            item("q2", &["C"], Some("mine")),
        ];

        let updated = answered_input(input.clone(), &questions, &answers);

        assert_eq!(updated["questions"], input["questions"]);
        assert_eq!(
            updated["answers"],
            json!({ "One?": "A, B", "Two?": "C, mine" })
        );
    }
}
