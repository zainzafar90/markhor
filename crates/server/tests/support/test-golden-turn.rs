use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::usage::Usage;
use serde_json::Value;

use crate::support::fixture::fixture;

pub const FIXTURE_CONVERSATION: &str = "01920000-0000-7000-8000-00000000c001";
pub const FIXTURE_COMMAND: &str = "01920000-0000-7000-8000-00000000a001";
pub const FIXTURE_RUN: &str = "01920000-0000-7000-8000-00000000b001";

pub fn golden_turn() -> Script {
    Script::new()
        .session()
        .reasoning("Greeting.")
        .text("Hi")
        .tool_call("t1", "Read", "{\"file_path\":\"README.md\"}")
        .tool_result("t1", false, "# Markhor")
        .step(Step::Emit(AdapterEvent::Usage(golden_usage())))
        .completed()
}

fn golden_usage() -> Usage {
    serde_json::from_value(fixture("event-run-usage")["data"].clone()).unwrap()
}

pub fn with_fixture_run(value: &Value, run_id: &str) -> Value {
    serde_json::from_str(&value.to_string().replace(run_id, FIXTURE_RUN)).unwrap()
}
