use std::time::{Duration, Instant};

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::{ConversationId, QuestionId};
use markhor_contract::question::QuestionStatus;
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{WAIT, page};

pub fn pick(labels: &[&str]) -> Value {
    json!({
        "action": "answer",
        "answers": [{ "question_id": "q1", "labels": labels, "other": null }],
    })
}

pub fn skip() -> Value {
    json!({ "action": "skip", "answers": [] })
}

pub async fn answer(client: &Client, question_id: QuestionId, body: &Value) -> HttpReply {
    client
        .post(&format!("/v1/questions/{question_id}/answer"), body)
        .await
}

pub fn question_blocks(blocks: &[Block]) -> Vec<(QuestionId, QuestionStatus)> {
    blocks
        .iter()
        .filter_map(|block| match block.kind {
            BlockKind::Question {
                question_id,
                status,
                ..
            } => Some((question_id, status)),
            _ => None,
        })
        .collect()
}

pub async fn question_status(client: &Client, conversation: ConversationId) -> QuestionStatus {
    let blocks = page(client, conversation).await.blocks;

    question_blocks(&blocks)[0].1
}

/* waits for the first question block */
pub async fn wait_question(client: &Client, conversation: ConversationId) -> QuestionId {
    let deadline = Instant::now() + WAIT;

    loop {
        let blocks = page(client, conversation).await.blocks;

        if let Some((question_id, _)) = question_blocks(&blocks).first() {
            return *question_id;
        }

        assert!(Instant::now() < deadline, "no question block appeared");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn answered_events(events: &[EventEnvelope]) -> Vec<(QuestionId, QuestionStatus)> {
    events
        .iter()
        .filter_map(|event| match event.event {
            Event::RunQuestionAnswered {
                question_id,
                status,
                ..
            } => Some((question_id, status)),
            _ => None,
        })
        .collect()
}
