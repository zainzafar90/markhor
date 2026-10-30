use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use crate::wire::text_at;

/* the model's own tool; Codex reports it as an event */
pub const PLAN_TOOL: &str = "update_plan";

/* the whole plan each time, as a finished tool call */
pub fn plan_events(params: &Value, index: u32) -> Vec<AdapterEvent> {
    let Some(plan) = params.get("plan").filter(|plan| plan.is_array()) else {
        tracing::warn!("codex plan update without a plan");

        return Vec::new();
    };
    let tool_id = format!("plan:{}:{index}", text_at(params, "/turnId"));
    let explanation = params.get("explanation").cloned().unwrap_or(Value::Null);
    let input = json!({ "explanation": explanation, "plan": plan }).to_string();

    vec![
        AdapterEvent::ToolCall {
            tool_id: tool_id.clone(),
            name: PLAN_TOOL.to_owned(),
            input,
        },
        AdapterEvent::ToolResult {
            tool_id,
            is_error: false,
            output: String::new(),
        },
    ]
}
