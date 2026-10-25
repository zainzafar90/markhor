use serde::Deserialize;
use serde_json::{Value, json};

use crate::null_default::null_default;

#[derive(Debug, Deserialize)]
pub struct ControlRequest {
    pub request_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request: ControlRequestBody,
}

#[derive(Debug, Default, Deserialize)]
pub struct ControlRequestBody {
    #[serde(default, deserialize_with = "null_default")]
    pub subtype: String,
    #[serde(default, deserialize_with = "null_default")]
    pub tool_name: String,
    #[serde(default)]
    pub input: Value,
}

pub fn allow_line(request_id: &str, input: Value) -> String {
    success_line(
        request_id,
        json!({ "behavior": "allow", "updatedInput": input }),
    )
}

pub fn deny_line(request_id: &str, message: &str) -> String {
    success_line(
        request_id,
        json!({ "behavior": "deny", "message": message }),
    )
}

pub fn error_line(request_id: &str, message: &str) -> String {
    json!({
        "type": "control_response",
        "response": { "subtype": "error", "request_id": request_id, "error": message },
    })
    .to_string()
}

fn success_line(request_id: &str, response: Value) -> String {
    json!({
        "type": "control_response",
        "response": { "subtype": "success", "request_id": request_id, "response": response },
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Value {
        serde_json::from_str(line).unwrap()
    }

    #[test]
    fn allow_echoes_the_original_input() {
        let line = parse(&allow_line("r1", json!({ "command": "ls" })));

        assert_eq!(line["type"], "control_response");
        assert_eq!(line["response"]["subtype"], "success");
        assert_eq!(line["response"]["request_id"], "r1");
        assert_eq!(line["response"]["response"]["behavior"], "allow");
        assert_eq!(
            line["response"]["response"]["updatedInput"]["command"],
            "ls"
        );
    }

    #[test]
    fn deny_and_error_carry_the_message() {
        let deny = parse(&deny_line("r2", "no"));
        let error = parse(&error_line("r3", "nope"));

        assert_eq!(deny["response"]["response"]["behavior"], "deny");
        assert_eq!(deny["response"]["response"]["message"], "no");
        assert_eq!(error["response"]["subtype"], "error");
        assert_eq!(error["response"]["request_id"], "r3");
        assert_eq!(error["response"]["error"], "nope");
    }
}
