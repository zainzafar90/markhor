use serde::Deserialize;
use serde_json::{Value, json};

use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::tool_args::{parse_args, trimmed_within};
use crate::mcp::tool_output::ToolOutput;

const MAX_RECAP: usize = 300;
const MAX_QUESTION: usize = 100;
const MAX_REPLIES: usize = 2;
const MAX_REPLY: usize = 24;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    recap: String,
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    replies: Option<Vec<String>>,
}

fn required(field: &str, text: &str, max: usize) -> McpResult<String> {
    let clean = trimmed_within(field, text, max)?;

    if clean.is_empty() {
        return Err(McpFailure::refused(format!("{field} is empty")));
    }

    Ok(clean)
}

fn question_of(raw: Option<String>) -> McpResult<Option<String>> {
    let Some(text) = raw else {
        return Ok(None);
    };
    let clean = trimmed_within("question", &text, MAX_QUESTION)?;

    Ok((!clean.is_empty()).then_some(clean))
}

fn replies_of(raw: Option<Vec<String>>, question: Option<&str>) -> McpResult<Vec<String>> {
    let raw = raw.unwrap_or_default();

    if raw.is_empty() {
        return Ok(raw);
    }

    if question.is_none() {
        return Err(McpFailure::refused("replies need a question"));
    }

    if raw.len() > MAX_REPLIES {
        return Err(McpFailure::refused("replies is at most 2"));
    }

    raw.iter()
        .map(|reply| required("a reply", reply, MAX_REPLY))
        .collect()
}

fn shaped(args: Args) -> McpResult<Value> {
    let recap = required("recap", &args.recap, MAX_RECAP)?;
    let question = question_of(args.question)?;
    let replies = replies_of(args.replies, question.as_deref())?;
    let mut value = json!({ "recap": recap });

    if let Some(question) = question {
        value["question"] = json!(question);
    }

    if !replies.is_empty() {
        value["replies"] = json!(replies);
    }

    Ok(value)
}

pub async fn next_step(args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;

    shaped(args).map(ToolOutput::plain)
}

#[cfg(test)]
#[path = "mcp-tool-next-step-tests.rs"]
mod tests;
