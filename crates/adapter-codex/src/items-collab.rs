/* ported from T3 Code (MIT): packages/effect-codex-app-server/src/_generated/schema.gen.ts */
use serde_json::{Value, json};

use crate::items::ToolItem;
use crate::wire::text_at;

/* the name Agent plus a description reads as sub-agent */
pub const AGENT: &str = "Agent";

pub fn collab_item(item: &Value) -> Option<ToolItem> {
    let id = text_at(item, "/id");

    if id.is_empty() {
        return None;
    }

    let shaped = match text_at(item, "/type") {
        "collabAgentToolCall" => collab_call(item),
        "subAgentActivity" => sub_agent_activity(item),
        _ => return None,
    };

    Some(ToolItem {
        id: id.to_owned(),
        name: AGENT.to_owned(),
        item: shaped,
    })
}

fn collab_call(item: &Value) -> Value {
    let tool = text_at(item, "/tool");
    let prompt = text_at(item, "/prompt");
    let description = first_line(prompt).unwrap_or_else(|| phrase(tool).to_owned());

    let mut shaped = json!({
        "description": description,
        "tool": tool,
        "status": text_at(item, "/status"),
        "aggregatedOutput": states_text(item),
    });

    for (key, text) in [("prompt", prompt), ("model", text_at(item, "/model"))] {
        if !text.is_empty() {
            shaped[key] = json!(text);
        }
    }

    shaped
}

fn sub_agent_activity(item: &Value) -> Value {
    let path = text_at(item, "/agentPath");
    let name = path.rsplit('/').next().filter(|name| !name.is_empty());
    let what = match text_at(item, "/kind") {
        "started" => "started",
        "interacted" => "got a message",
        "interrupted" => "was interrupted",
        "completed" => "finished",
        _ => "changed",
    };

    json!({ "description": format!("{} {what}", name.unwrap_or("sub-agent")), "status": "completed" })
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

fn phrase(tool: &str) -> &'static str {
    match tool {
        "spawnAgent" => "start sub-agent",
        "sendInput" | "sendMessage" => "message sub-agent",
        "followupTask" => "follow up with sub-agent",
        "resumeAgent" => "resume sub-agent",
        "wait" => "wait for sub-agents",
        "closeAgent" => "close sub-agent",
        "interruptAgent" => "interrupt sub-agent",
        "listAgents" => "list sub-agents",
        _ => "sub-agent",
    }
}

/* each agent's message, else its status */
fn states_text(item: &Value) -> String {
    let Some(states) = item.get("agentsStates").and_then(Value::as_object) else {
        return String::new();
    };

    states
        .values()
        .map(|state| match text_at(state, "/message") {
            "" => text_at(state, "/status"),
            message => message,
        })
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}
