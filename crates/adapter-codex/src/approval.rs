use serde_json::{Value, json};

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

pub fn decision_line(id: &Value, allow: bool) -> String {
    let decision = if allow { "accept" } else { "decline" };

    reply_line(id, json!({ "decision": decision }))
}

/* permissions grant the request or nothing, this turn only */
pub fn reply_for(id: &Value, tool: &ToolItem, allow: bool) -> String {
    if tool.name != "permissions" {
        return decision_line(id, allow);
    }

    let granted = match allow {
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
                _ => decision_line(id, false),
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
mod tests {
    use super::*;

    #[test]
    fn command_approvals_carry_their_item() {
        let params = json!({ "itemId": "c1", "command": "rm -rf /tmp/x", "threadId": "th" });

        let Request::Approval(tool) =
            classify(&json!(9), "item/commandExecution/requestApproval", &params)
        else {
            panic!("not an approval");
        };

        assert_eq!(tool.id, "c1");
        assert_eq!(tool.name, "commandExecution");
    }

    #[test]
    fn decisions_map_to_accept_and_decline() {
        assert_eq!(
            decision_line(&json!(9), true),
            r#"{"id":9,"result":{"decision":"accept"}}"#
        );
        assert_eq!(
            decision_line(&json!("a"), false),
            r#"{"id":"a","result":{"decision":"decline"}}"#
        );
    }

    #[test]
    fn off_schema_questions_are_declined_with_a_message() {
        let params = json!({ "itemId": "q1", "questions": [], "isBlocking": true });

        let Request::Question { reply, tool } =
            classify(&json!(5), "item/tool/requestUserInput", &params)
        else {
            panic!("not a question");
        };

        assert!(reply.contains(QUESTION_OUTPUT), "{reply}");
        assert_eq!(tool.id, "q1");
    }

    #[test]
    fn elicitations_are_declined() {
        let params = json!({ "serverName": "linear", "message": "Pick one" });

        let Request::Question { reply, tool } =
            classify(&json!(6), "mcpServer/elicitation/request", &params)
        else {
            panic!("not a question");
        };

        assert_eq!(reply, r#"{"id":6,"result":{"action":"decline"}}"#);
        assert_eq!(tool.id, "elicitation-6");
    }

    #[test]
    fn other_requests_get_a_method_error() {
        let Request::Refuse(reply) = classify(&json!("q"), "attestation/generate", &json!({}))
        else {
            panic!("not refused");
        };

        assert!(reply.contains(r#""code":-32601"#));
    }

    #[test]
    fn permission_requests_grant_the_request_or_nothing() {
        let params = json!({
            "itemId": "perm-1",
            "cwd": "/w",
            "permissions": { "network": { "enabled": true } }
        });
        let Request::Approval(tool) =
            classify(&json!(4), "item/permissions/requestApproval", &params)
        else {
            panic!("expected an approval");
        };

        assert!(
            reply_for(&json!(4), &tool, true)
                .contains(r#""permissions":{"network":{"enabled":true}}"#)
        );
        assert!(reply_for(&json!(4), &tool, false).contains(r#""permissions":{}"#));
        assert!(reply_for(&json!(4), &tool, true).contains(r#""scope":"turn""#));
    }
}
