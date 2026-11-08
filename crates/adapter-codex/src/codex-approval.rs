use serde_json::{Value, json};

use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::question::AgentQuestion;

use crate::items::{ToolItem, tool_item};
use crate::question::questions;
use crate::wire::{error_reply_line, native_id, reply_line, text_at};

pub const DENIED_OUTPUT: &str = "Denied in Markhor.";
pub const QUESTION_OUTPUT: &str = "Markhor can't answer questions yet";

pub enum Request {
    Approval(ToolItem),
    Ask(Vec<AgentQuestion>),
    Question { reply: String, tool: ToolItem },
    Refuse(String),
}

pub fn classify(id: &Value, method: &str, params: &Value) -> Request {
    match method {
        "item/commandExecution/requestApproval" => approval(id, "commandExecution", params),
        "item/fileChange/requestApproval" => approval(id, "fileChange", params),
        "item/permissions/requestApproval" => approval(id, "permissions", params),
        "item/tool/requestUserInput" => match questions(params) {
            Some(asked) => Request::Ask(asked),
            None => question(
                error_reply_line(id, -32000, QUESTION_OUTPUT),
                as_item(params, "requestUserInput", text_at(params, "/itemId")),
            ),
        },
        "mcpServer/elicitation/request" => question(
            reply_line(id, json!({ "action": "decline" })),
            as_item(
                params,
                "mcpServerElicitation",
                &format!("elicitation-{}", native_id(id)),
            ),
        ),
        other => {
            tracing::debug!(method = other, "unsupported codex server request");

            Request::Refuse(error_reply_line(
                id,
                -32601,
                &format!("unsupported method: {other}"),
            ))
        }
    }
}

pub fn decision_line(id: &Value, answer: ApprovalAnswer) -> String {
    let decision = match answer {
        ApprovalAnswer::Allow => "accept",
        ApprovalAnswer::AllowSession => "acceptForSession",
        ApprovalAnswer::Deny => "decline",
    };

    reply_line(id, json!({ "decision": decision }))
}

/* session answers apply to commands and edits only */
pub fn can_allow_session(tool: &ToolItem) -> bool {
    matches!(tool.name.as_str(), "commandExecution" | "fileChange")
}

/* grant the request or nothing, this turn only */
pub fn reply_for(id: &Value, tool: &ToolItem, answer: ApprovalAnswer) -> String {
    if tool.name != "permissions" {
        return decision_line(id, answer);
    }

    let granted = match answer.allows() {
        true => tool
            .item
            .get("permissions")
            .cloned()
            .unwrap_or_else(|| json!({})),
        false => json!({}),
    };

    reply_line(id, json!({ "permissions": granted, "scope": "turn" }))
}

fn approval(id: &Value, kind: &str, params: &Value) -> Request {
    match as_item(params, kind, text_at(params, "/itemId")) {
        Some(tool) => Request::Approval(tool),
        None => {
            tracing::warn!(kind, "declined codex approval without an item id");

            let reply = match kind {
                "permissions" => reply_line(id, json!({ "permissions": {}, "scope": "turn" })),
                _ => decision_line(id, ApprovalAnswer::Deny),
            };

            Request::Refuse(reply)
        }
    }
}

fn question(reply: String, tool: Option<ToolItem>) -> Request {
    match tool {
        Some(tool) => Request::Question { reply, tool },
        None => Request::Refuse(reply),
    }
}

fn as_item(params: &Value, kind: &str, id: &str) -> Option<ToolItem> {
    let mut item = params.clone();

    if let Some(fields) = item.as_object_mut() {
        fields.insert("type".into(), kind.into());
        fields.insert("id".into(), id.into());
    }

    tool_item(&item)
}

#[cfg(test)]
#[path = "approval-tests.rs"]
mod tests;
