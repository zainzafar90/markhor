use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::AdapterNote;
use markhor_contract::block::{BlockKind, BlockPage, parked_reply_block_id};
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;
use markhor_contract::tool_image::ToolImage;
use rusqlite::params;
use serde_json::Value;

use crate::support::client::Client;
use crate::support::flow::{WAIT, create_conversation, journal, of_type};
use crate::support::recovery::database;
use crate::support::server::TestServer;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nbody";

async fn step(adapter: &FakeAdapter, chat: ConversationId, burst: RunId, step: ParkedStep) {
    let note = AdapterNote::ParkedStep {
        conversation_id: chat,
        burst_id: burst,
        step,
    };

    assert!(adapter.notes.send(note).await);
}

/* a self-started burst: a read with an image */
pub async fn parked_burst(client: &Client, adapter: &FakeAdapter, chat: ConversationId) {
    let burst = RunId::new_v7();
    let call = ParkedStep::Call {
        tool_id: "toolu_shot".to_owned(),
        name: "Read".to_owned(),
        input: r#"{"file_path":"/tmp/shot.png"}"#.to_owned(),
    };
    let image = ToolImage {
        media_type: "image/png".to_owned(),
        data: PNG.to_vec(),
    };
    let result = ParkedStep::Result {
        tool_id: "toolu_shot".to_owned(),
        is_error: false,
        output: "seen".to_owned(),
        images: vec![image],
    };

    step(adapter, chat, burst, call).await;
    step(adapter, chat, burst, result).await;

    let deadline = Instant::now() + WAIT;

    while !of_type(&journal(client).await, "run.tool_result")
        .iter()
        .any(|event| event.run_id == Some(burst) && event.command_id.is_none())
    {
        assert!(Instant::now() < deadline, "no burst step recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let page: BlockPage = client
        .get(&format!("/v1/conversations/{chat}/blocks"))
        .await
        .json();
    let shot = page
        .blocks
        .iter()
        .find(|block| block.run_id == Some(burst))
        .expect("no burst block");

    assert!(shot.command_id.is_none());
    assert!(
        matches!(&shot.kind, BlockKind::Tool { output_preview: Some(text), images, .. }
        if text == "seen" && images.len() == 1)
    );
}

/* no server writes it now; old journals serve it */
pub async fn legacy_parked_tool_journal() -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = create_conversation(&server.client()).await;
    let last = journal(&server.client()).await.pop().unwrap();
    let seq = last.seq + 1;
    let envelope = EventEnvelope {
        seq,
        conversation_id: Some(chat),
        run_id: None,
        command_id: None,
        event: Event::ConversationParkedTool {
            block_id: parked_reply_block_id(chat, seq),
            text: "Used Bash: ls".to_owned(),
        },
        ..last
    };

    server.stop();
    database(dir.path())
        .execute(
            "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
             VALUES (?1, ?2, ?3, 'conversation.parked_tool', ?4)",
            params![
                seq,
                envelope.journal_generation,
                chat.to_string(),
                serde_json::to_string(&envelope).unwrap()
            ],
        )
        .unwrap();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let events = journal(&server.client()).await;

    server.stop();

    events
        .iter()
        .map(|event| serde_json::to_value(event).unwrap())
        .collect()
}
