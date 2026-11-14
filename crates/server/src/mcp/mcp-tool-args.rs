use markhor_contract::ids::ConversationId;
use serde::de::DeserializeOwned;
use serde_json::Value;
use uuid::Uuid;

use crate::mcp::failure::{McpFailure, McpResult};

pub const MAX_TEXT_BYTES: usize = 64 * 1024;

const MAX_KEY_CHARS: usize = 64;

/* serde echoes bad values; repeat only field problems */
pub fn parse_args<T: DeserializeOwned>(args: Value) -> McpResult<T> {
    serde_json::from_value(args).map_err(|error| {
        let text = error.to_string();
        let names_a_field = text.starts_with("missing field")
            || text.starts_with("unknown field")
            || text.starts_with("unknown variant");

        if names_a_field {
            return McpFailure::refused(format!("bad arguments: {text}"));
        }

        McpFailure::refused("bad arguments: a value has the wrong type or shape")
    })
}

pub fn parse_chat(text: &str) -> McpResult<ConversationId> {
    Uuid::parse_str(text)
        .map(ConversationId)
        .map_err(|_| McpFailure::refused("chat_id is not a chat id"))
}

/* keys reach ids and logs: plain characters only */
pub fn check_key(key: &str) -> McpResult<()> {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-');

    if key.is_empty() || key.chars().count() > MAX_KEY_CHARS || !key.chars().all(plain) {
        return Err(McpFailure::refused(
            "key is 1 to 64 letters, digits, dots, colons, dashes or underscores",
        ));
    }

    Ok(())
}

pub fn check_text(field: &str, text: &str) -> McpResult<()> {
    if text.trim().is_empty() {
        return Err(McpFailure::refused(format!("{field} is empty")));
    }

    if text.len() > MAX_TEXT_BYTES {
        return Err(McpFailure::refused(format!("{field} is over 64 KiB")));
    }

    if text.contains('\0') {
        return Err(McpFailure::refused(format!("{field} has a NUL character")));
    }

    Ok(())
}

/* limits count characters after trimming; over is refused */
pub fn trimmed_within(field: &str, text: &str, max_chars: usize) -> McpResult<String> {
    let trimmed = text.trim();

    if trimmed.contains('\0') {
        return Err(McpFailure::refused(format!("{field} has a NUL character")));
    }

    if trimmed.chars().count() > max_chars {
        return Err(McpFailure::refused(format!(
            "{field} is over {max_chars} characters"
        )));
    }

    Ok(trimmed.to_owned())
}

#[cfg(test)]
#[path = "mcp-tool-args-tests.rs"]
mod tests;
