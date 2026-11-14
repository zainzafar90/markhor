#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::block::{Block, BlockKind, tool_block_id};
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::parked_step::{INTERRUPTED_STEP_TEXT, ParkedStep};
use serde_json::Value;

fn read_fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("{name}.json"));

    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_burst_step_is_a_tool_block_with_a_run_id_and_no_command() {
    let block: Block = serde_json::from_value(read_fixture("block-tool-burst")).unwrap();
    let burst = block.run_id.unwrap();

    assert!(block.command_id.is_none());
    assert!(
        matches!(&block.kind, BlockKind::Tool { tool_id, images, .. }
        if block.block_id == tool_block_id(burst, tool_id) && images.len() == 1)
    );
}

#[test]
fn a_burst_tool_call_is_an_ordinary_run_tool_call_without_a_command() {
    let envelope: EventEnvelope =
        serde_json::from_value(read_fixture("burst-tool-call-envelope")).unwrap();

    assert!(envelope.command_id.is_none());
    assert!(envelope.run_id.is_some());
    assert!(matches!(&envelope.event, Event::RunToolCall(call) if call.name == "Read"));
}

#[test]
fn an_interrupted_step_is_a_failed_result_with_no_images() {
    let step = ParkedStep::interrupted("toolu_1".to_owned());

    assert_eq!(
        step,
        ParkedStep::Result {
            tool_id: "toolu_1".to_owned(),
            is_error: true,
            output: INTERRUPTED_STEP_TEXT.to_owned(),
            images: Vec::new(),
        }
    );
}
