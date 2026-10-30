use std::time::{Duration, Instant};

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::{ApprovalStatus, Event, EventEnvelope};
use markhor_contract::ids::{ApprovalId, ConversationId};
use serde_json::json;

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{WAIT, page};

pub fn ask(native_id: &str) -> [&str; 3] {
    [native_id, "Bash", "touch markhor-approval-test"]
}

pub async fn decide(client: &Client, approval_id: ApprovalId, decision: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/approvals/{approval_id}/decision"),
            &json!({ "decision": decision }),
        )
        .await
}

pub fn approval_blocks(blocks: &[Block]) -> Vec<(ApprovalId, ApprovalStatus)> {
    blocks
        .iter()
        .filter_map(|block| match block.kind {
            BlockKind::Approval {
                approval_id,
                status,
                ..
            } => Some((approval_id, status)),
            _ => None,
        })
        .collect()
}

pub async fn approval_status(client: &Client, conversation: ConversationId) -> ApprovalStatus {
    let blocks = page(client, conversation).await.blocks;

    approval_blocks(&blocks)[0].1
}

/* waits for the first approval block */
pub async fn wait_approval(client: &Client, conversation: ConversationId) -> ApprovalId {
    let deadline = Instant::now() + WAIT;

    loop {
        let blocks = page(client, conversation).await.blocks;

        if let Some((approval_id, _)) = approval_blocks(&blocks).first() {
            return *approval_id;
        }

        assert!(Instant::now() < deadline, "no approval block appeared");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn resolutions(events: &[EventEnvelope]) -> Vec<(ApprovalId, ApprovalStatus)> {
    events
        .iter()
        .filter_map(|event| match event.event {
            Event::RunApprovalResolved {
                approval_id,
                status,
            } => Some((approval_id, status)),
            _ => None,
        })
        .collect()
}
