use serde_json::{Value, json};

use crate::items::{ToolItem, tool_item};
use crate::wire::{error_reply_line, reply_line, text_at};

pub const DECLINED_OUTPUT: &str = "Declined: Zenro has no approvals UI yet.";

pub struct Answer {
    pub reply: String,
    pub declined: Option<ToolItem>,
}

/* every approval is declined until Zenro asks */
pub fn answer(id: &Value, method: &str, params: &Value) -> Answer {
    let kind = match method {
        "item/commandExecution/requestApproval" => "commandExecution",
        "item/fileChange/requestApproval" => "fileChange",
        other => {
            tracing::debug!(method = other, "unsupported codex server request");

            return Answer {
                reply: error_reply_line(id, -32601, &format!("unsupported method: {other}")),
                declined: None,
            };
        }
    };

    let mut item = params.clone();

    if let Some(fields) = item.as_object_mut() {
        fields.insert("type".into(), kind.into());
        fields.insert("id".into(), text_at(params, "/itemId").into());
    }

    Answer {
        reply: reply_line(id, json!({ "decision": "decline" })),
        declined: tool_item(&item),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_approvals_are_declined_with_the_item() {
        let params = json!({ "itemId": "c1", "command": "rm -rf /tmp/x", "threadId": "th" });

        let answer = answer(&json!(9), "item/commandExecution/requestApproval", &params);
        let declined = answer.declined.unwrap();

        assert_eq!(answer.reply, r#"{"id":9,"result":{"decision":"decline"}}"#);
        assert_eq!(declined.id, "c1");
        assert_eq!(declined.name, "commandExecution");
    }

    #[test]
    fn other_requests_get_a_method_error() {
        let answer = answer(&json!("q"), "item/tool/requestUserInput", &json!({}));

        assert!(answer.declined.is_none());
        assert!(answer.reply.contains(r#""code":-32601"#));
    }
}
