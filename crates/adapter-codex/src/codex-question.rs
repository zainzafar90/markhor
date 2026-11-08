use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionOption};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::wire::{error_reply_line, reply_line};

pub const SKIPPED_OUTPUT: &str = "Skipped in Markhor";

#[derive(Deserialize)]
struct Params {
    #[serde(rename = "isBlocking")]
    _is_blocking: bool,
    #[serde(rename = "itemId")]
    _item_id: String,
    #[serde(rename = "threadId")]
    _thread_id: String,
    #[serde(rename = "turnId")]
    _turn_id: String,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Question {
    id: String,
    header: String,
    question: String,
    #[serde(default)]
    is_other: bool,
    #[serde(default)]
    is_secret: bool,
    options: Option<Vec<QuestionOption>>,
}

/* secret answers would be stored in plain text */
pub fn questions(params: &Value) -> Option<Vec<AgentQuestion>> {
    let params = Params::deserialize(params).ok()?;

    if params.questions.is_empty() || params.questions.iter().any(|asked| asked.is_secret) {
        return None;
    }

    Some(params.questions.into_iter().map(agent_question).collect())
}

fn agent_question(asked: Question) -> AgentQuestion {
    let options = asked.options.unwrap_or_default();

    AgentQuestion {
        id: asked.id,
        header: asked.header,
        question: asked.question,
        allow_other: asked.is_other || options.is_empty(),
        options,
        multi_select: false,
    }
}

pub fn answer_line(id: &Value, answers: &[AnswerItem]) -> String {
    let mut by_question = Map::new();

    for answer in answers {
        let mut texts = answer.labels.clone();

        texts.extend(answer.other.clone());
        by_question.insert(answer.question_id.clone(), json!({ "answers": texts }));
    }

    reply_line(id, json!({ "answers": by_question }))
}

pub fn skip_line(id: &Value) -> String {
    error_reply_line(id, -32000, SKIPPED_OUTPUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(questions: Value) -> Value {
        json!({
            "threadId": "th",
            "turnId": "t1",
            "itemId": "ask-1",
            "isBlocking": true,
            "autoResolutionMs": null,
            "questions": questions,
        })
    }

    #[test]
    fn schema_questions_map_to_cards() {
        let asked = params(json!([
            {
                "id": "q1",
                "header": "Pick",
                "question": "Which one?",
                "isOther": true,
                "options": [{ "label": "A", "description": "first" }]
            },
            { "id": "q2", "header": "Name", "question": "Call it?", "options": null }
        ]));

        let mapped = questions(&asked).unwrap();

        assert_eq!(mapped[0].options[0].label, "A");
        assert!(mapped[0].allow_other && !mapped[0].multi_select);
        assert!(mapped[1].options.is_empty() && mapped[1].allow_other);
        assert_eq!(mapped[1].header, "Name");
    }

    #[test]
    fn options_without_is_other_are_closed() {
        let asked = params(json!([{
            "id": "q1",
            "header": "Pick",
            "question": "Which one?",
            "options": [{ "label": "A", "description": "" }]
        }]));

        assert!(!questions(&asked).unwrap()[0].allow_other);
    }

    #[test]
    fn off_schema_empty_and_secret_questions_are_unmappable() {
        let secret = json!([{ "id": "q", "header": "h", "question": "p", "isSecret": true }]);
        let unlabeled = json!([{ "id": "q", "header": "h", "question": "p", "options": [{}] }]);

        assert!(questions(&params(secret)).is_none());
        assert!(questions(&params(unlabeled)).is_none());
        assert!(questions(&params(json!([]))).is_none());
        assert!(questions(&json!({ "itemId": "ask-1", "questions": [] })).is_none());
    }

    #[test]
    fn answers_and_skips_use_the_response_shape() {
        let answers = [
            AnswerItem {
                question_id: "q1".into(),
                labels: vec!["A".into()],
                other: Some("and more".into()),
            },
            AnswerItem {
                question_id: "q2".into(),
                labels: vec![],
                other: None,
            },
        ];

        assert_eq!(
            answer_line(&json!(7), &answers),
            r#"{"id":7,"result":{"answers":{"q1":{"answers":["A","and more"]},"q2":{"answers":[]}}}}"#
        );
        assert_eq!(
            serde_json::from_str::<Value>(&skip_line(&json!(7))).unwrap(),
            json!({ "id": 7, "error": { "code": -32000, "message": SKIPPED_OUTPUT } })
        );
    }
}
