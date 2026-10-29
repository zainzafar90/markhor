use crate::conversation::reason_redact::short_text;

const TOOL_MAX: usize = 60;
const WORD_MAX: usize = 40;
const PATH_MAX: usize = 120;
const COMMAND_TOOLS: [&str; 3] = ["bash", "shell", "exec"];
const FILE_TOOLS: [&str; 4] = ["edit", "write", "multiedit", "notebookedit"];

/* the program, never its arguments or env values */
fn first_program(command: &str) -> Option<String> {
    let word = command
        .split_whitespace()
        .find(|word| !word.contains('='))?;

    if word.starts_with(['{', '[']) {
        return None;
    }

    let name = word.rsplit('/').next().unwrap_or(word);

    Some(short_text(name, WORD_MAX)).filter(|name| !name.is_empty())
}

/* path comes first; json is not one */
fn file_path(summary: &str) -> Option<String> {
    let line = summary.lines().next()?.trim();

    if line.is_empty() || line.starts_with(['{', '[']) {
        return None;
    }

    Some(short_text(line, PATH_MAX))
}

/* tool kind plus short target only */
pub fn safe_approval_summary(tool_name: &str, raw: &str) -> String {
    let tool = short_text(tool_name, TOOL_MAX);
    let kind = tool_name.to_lowercase();

    if let Some(program) = first_program(raw).filter(|_| COMMAND_TOOLS.contains(&kind.as_str())) {
        return format!("{tool}: {program}");
    }

    if let Some(path) = file_path(raw).filter(|_| FILE_TOOLS.contains(&kind.as_str())) {
        return format!("{tool}: {path}");
    }

    format!("Wants to use {tool}")
}

#[cfg(test)]
#[path = "conversation-ask-summary-tests.rs"]
mod tests;
