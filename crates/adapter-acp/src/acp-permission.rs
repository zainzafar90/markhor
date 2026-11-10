use markhor_contract::agent_controls::PermissionMode;
use serde_json::{Value, json};

use crate::acp_tool::tool_name_and_input;

const SUMMARY_CAP: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

impl OptionKind {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "allow_once" => Some(Self::AllowOnce),
            "allow_always" => Some(Self::AllowAlways),
            "reject_once" => Some(Self::RejectOnce),
            "reject_always" => Some(Self::RejectAlways),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::AllowOnce => "allow once",
            Self::AllowAlways => "always allow",
            Self::RejectOnce => "reject",
            Self::RejectAlways => "always reject",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermOption {
    pub id: String,
    pub kind: OptionKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub session_id: String,
    pub tool_name: String,
    pub edits: bool,
    pub summary: String,
    pub options: Vec<PermOption>,
}

pub fn parse_ask(params: &Value) -> Ask {
    let call = params.get("toolCall").cloned().unwrap_or(Value::Null);
    let (tool_name, input) = tool_name_and_input(&call);
    let kind = call.get("kind").and_then(Value::as_str).unwrap_or("");
    let options = params
        .get("options")
        .and_then(Value::as_array)
        .map(|options| options.iter().filter_map(parse_option).collect())
        .unwrap_or_default();
    let mut ask = Ask {
        session_id: text_of(params, "sessionId"),
        tool_name,
        edits: matches!(kind, "edit" | "delete" | "move"),
        summary: String::new(),
        options,
    };

    ask.summary = summary_of(&call, &input, &ask.options);

    ask
}

fn text_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn parse_option(option: &Value) -> Option<PermOption> {
    let id = option.get("optionId").and_then(Value::as_str)?;
    let kind = OptionKind::parse(option.get("kind").and_then(Value::as_str)?)?;

    (!id.is_empty()).then(|| PermOption {
        id: id.to_owned(),
        kind,
    })
}

/* card text is ours, never the agent's */
fn summary_of(call: &Value, input: &str, options: &[PermOption]) -> String {
    let title = text_of(call, "title");
    let what = match title.trim().is_empty() {
        true => input.to_owned(),
        false => title,
    };
    let offered: Vec<&str> = options.iter().map(|option| option.kind.label()).collect();
    let line = format!("{what}\nAgent options: {}", offered.join(", "));
    let clean: Vec<char> = line
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect();

    /* the server masks a secret cut here */
    match clean.len() > SUMMARY_CAP {
        true => clean[..SUMMARY_CAP - 1]
            .iter()
            .chain(['…'].iter())
            .collect(),
        false => clean.into_iter().collect(),
    }
}

/* allow once before always; never widen */
pub fn allow_option(options: &[PermOption]) -> Option<&PermOption> {
    first_of(options, OptionKind::AllowOnce).or_else(|| first_of(options, OptionKind::AllowAlways))
}

/* only when the agent offered it */
pub fn always_option(options: &[PermOption]) -> Option<&PermOption> {
    first_of(options, OptionKind::AllowAlways)
}

/* the agent must have offered it */
pub fn reject_option(options: &[PermOption]) -> Option<&PermOption> {
    first_of(options, OptionKind::RejectOnce)
        .or_else(|| first_of(options, OptionKind::RejectAlways))
}

fn first_of(options: &[PermOption], kind: OptionKind) -> Option<&PermOption> {
    options.iter().find(|option| option.kind == kind)
}

/* allow kinds only; None means ask */
pub fn auto_answer(mode: PermissionMode, ask: &Ask) -> Option<&PermOption> {
    let allow = allow_option(&ask.options)?;

    match mode {
        PermissionMode::FullAccess => Some(allow),
        PermissionMode::AutoAcceptEdits if ask.edits => Some(allow),
        PermissionMode::AutoAcceptEdits | PermissionMode::Ask | PermissionMode::Auto => None,
    }
}

pub fn selected(option: &PermOption) -> Value {
    json!({ "outcome": { "outcome": "selected", "optionId": option.id } })
}

pub fn cancelled() -> Value {
    json!({ "outcome": { "outcome": "cancelled" } })
}

#[cfg(test)]
#[path = "acp-permission-tests.rs"]
mod tests;
