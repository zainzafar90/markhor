use markhor_contract::adapter::AdapterEvent;
use markhor_contract::plan_item::PlanItem;
use serde_json::{Value, json};

use crate::wire::text_at;

/* Codex reports the model's tool as an event */
pub const PLAN_TOOL: &str = "update_plan";

/* the card the Claude plan tool draws */
pub const PROPOSED_PLAN_TOOL: &str = "ExitPlanMode";

/* finished item beats streamed deltas */
pub fn proposed_plan_events(item: &Value) -> Vec<AdapterEvent> {
    let text = text_at(item, "/text");
    let Some(plan) = PlanItem::new(text) else {
        tracing::warn!("codex proposed plan without text");

        return Vec::new();
    };
    let Ok(input) = plan.tool_input() else {
        tracing::warn!("codex proposed plan could not be encoded");

        return Vec::new();
    };

    let tool_id = format!("proposed-plan:{}", text_at(item, "/id"));

    vec![
        AdapterEvent::ToolCall {
            tool_id: tool_id.clone(),
            name: PROPOSED_PLAN_TOOL.to_owned(),
            input,
        },
        AdapterEvent::ToolResult {
            tool_id,
            is_error: false,
            output: String::new(),
        },
    ]
}

/* whole plan each time, as a finished call */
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
