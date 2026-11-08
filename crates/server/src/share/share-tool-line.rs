use crate::share::tool_field::{exit_code, preview_field, shown_path};

pub const MAX_LINE_CHARS: usize = 140;

pub struct ToolStep {
    pub name: String,
    pub input_preview: String,
    pub is_error: Option<bool>,
    pub output_preview: Option<String>,
    /* reported by the agent; beats the output text */
    pub exit_code: Option<i32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Activity {
    Command,
    Edit,
    Read,
    Search,
    Fetch,
    Todo,
    Subagent,
    Other,
}

fn activity(name: &str) -> Activity {
    match name.to_ascii_lowercase().as_str() {
        "bash" | "shell" | "commandexecution" | "exec_command" | "local_shell" => Activity::Command,
        "edit" | "write" | "multiedit" | "notebookedit" | "filechange" | "apply_patch"
        | "patch" => Activity::Edit,
        "read" | "view" | "ls" | "list" => Activity::Read,
        "grep" | "glob" | "find" | "codesearch" | "websearch" => Activity::Search,
        "webfetch" => Activity::Fetch,
        "todowrite" | "update_plan" | "taskcreate" | "taskupdate" | "tasklist" => Activity::Todo,
        "task" | "agent" => Activity::Subagent,
        _ => Activity::Other,
    }
}

fn code(text: &str) -> String {
    format!("`{}`", text.replace('`', "'"))
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);

    authority.rsplit('@').next().unwrap_or(authority).to_owned()
}

fn path_phrase(verb: &str, step: &ToolStep, cwd: &str) -> String {
    match preview_field(&step.input_preview, &["file_path", "filePath", "path"]) {
        Some(path) => format!("{verb} {}", shown_path(&path, cwd)),
        None => format!("{verb} a file"),
    }
}

fn what_happened(step: &ToolStep, cwd: &str) -> String {
    let input = &step.input_preview;

    match activity(&step.name) {
        Activity::Command => match preview_field(input, &["command"]) {
            Some(command) => format!("Ran {}", code(&command)),
            None => "Ran a command".to_owned(),
        },
        Activity::Edit => path_phrase("Edited", step, cwd),
        Activity::Read => path_phrase("Read", step, cwd),
        Activity::Search => match preview_field(input, &["pattern", "query"]) {
            Some(pattern) => format!("Searched for {}", code(&pattern)),
            None => "Searched".to_owned(),
        },
        Activity::Fetch => match preview_field(input, &["url"]) {
            Some(url) => format!("Fetched {}", host_of(&url)),
            None => "Fetched a page".to_owned(),
        },
        Activity::Todo => "Updated the to-do list".to_owned(),
        Activity::Subagent => match preview_field(input, &["description"]) {
            Some(task) => format!("Ran a sub-agent: {task}"),
            None => "Ran a sub-agent".to_owned(),
        },
        Activity::Other => format!("Used {}", step.name),
    }
}

fn outcome(step: &ToolStep) -> Option<String> {
    if let Some(code) = step.exit_code.filter(|code| *code != 0) {
        return Some(format!("exit {code}"));
    }

    if step.is_error != Some(true) {
        return None;
    }

    let code = step.output_preview.as_deref().and_then(exit_code);

    Some(code.map_or_else(|| "failed".to_owned(), |code| format!("exit {code}")))
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cut(line: &str) -> String {
    if line.chars().count() <= MAX_LINE_CHARS {
        return line.to_owned();
    }

    let kept: String = line.chars().take(MAX_LINE_CHARS - 1).collect();

    format!("{}…", kept.trim_end())
}

pub fn tool_line(step: &ToolStep, cwd: &str) -> String {
    let said = one_line(&what_happened(step, cwd));
    let line = match outcome(step) {
        Some(outcome) => format!("{said} · {outcome}"),
        None => said,
    };

    cut(&line)
}

#[cfg(test)]
#[path = "share-tool-line-tests.rs"]
mod tests;
