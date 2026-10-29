pub const QUESTION_LABEL: &str = "Answer a question";

/* fixed text only; tool input never reaches a summary */
pub fn approval_label(tool_name: &str) -> &'static str {
    match tool_name.to_lowercase().as_str() {
        "bash" | "shell" | "exec" | "execute" | "command" => "Run a command",
        "edit" | "multiedit" | "notebookedit" => "Edit a file",
        "write" => "Write a file",
        "read" => "Read a file",
        "webfetch" | "fetch" => "Fetch a URL",
        _ => "Use a tool",
    }
}

#[cfg(test)]
#[path = "conversation-ask-summary-tests.rs"]
mod tests;
