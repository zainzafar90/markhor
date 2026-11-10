use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::QuestionId;
use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionStatus};
use markhor_contract::share::ShareItem;
use uuid::Uuid;

use crate::share::item_fixtures::*;

fn asked(status: QuestionStatus, labels: &[&str]) -> Block {
    block(
        2,
        BlockKind::Question {
            question_id: QuestionId(Uuid::nil()),
            questions: vec![AgentQuestion {
                id: "q1".to_owned(),
                header: "Store".to_owned(),
                question: "Which database?".to_owned(),
                options: Vec::new(),
                multi_select: false,
                allow_other: false,
            }],
            status,
            answers: vec![AnswerItem {
                question_id: "q1".to_owned(),
                labels: labels.iter().map(|label| (*label).to_owned()).collect(),
                other: None,
            }],
        },
    )
}

fn notices(blocks: &[Block]) -> Vec<String> {
    items(blocks, &request())
        .into_iter()
        .filter_map(|item| match item {
            ShareItem::Notice { text } => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn an_answered_question_shows_its_answer() {
    let found = notices(&[
        user(1, "go"),
        asked(QuestionStatus::Answered, &["Postgres"]),
    ]);

    assert_eq!(found, ["Question: Which database? → Postgres"]);
}

#[test]
fn a_skipped_question_says_so() {
    let found = notices(&[user(1, "go"), asked(QuestionStatus::Skipped, &[])]);

    assert_eq!(found, ["Question skipped: Which database? → no answer"]);
}

#[test]
fn pending_and_expired_questions_never_appear() {
    for status in [QuestionStatus::Pending, QuestionStatus::Expired] {
        assert!(notices(&[user(1, "go"), asked(status, &[])]).is_empty());
    }
}
