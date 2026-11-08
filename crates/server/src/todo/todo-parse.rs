use markhor_contract::todo_list::{TodoItem, TodoStatus};
use serde_json::Value;

/* a 1 MB item is clipped */
pub const ITEM_CHARS: usize = 500;
pub const MAX_ITEMS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoTool {
    /* Claude TodoWrite, OpenCode todowrite, Codex update_plan */
    Snapshot,
    TaskCreate,
    TaskUpdate,
    TaskList,
}

/* by exact tool name, never by "write" */
pub fn todo_tool(name: &str) -> Option<TodoTool> {
    if name.eq_ignore_ascii_case("todowrite") || name == "update_plan" {
        return Some(TodoTool::Snapshot);
    }

    match name {
        "TaskCreate" => Some(TodoTool::TaskCreate),
        "TaskUpdate" => Some(TodoTool::TaskUpdate),
        "TaskList" => Some(TodoTool::TaskList),
        _ => None,
    }
}

/* unknown and cancelled read as pending */
pub fn todo_status(value: Option<&Value>) -> TodoStatus {
    match value.and_then(Value::as_str).unwrap_or("") {
        "completed" | "complete" | "done" => TodoStatus::Completed,
        "in_progress" | "inProgress" | "in-progress" | "active" => TodoStatus::InProgress,
        _ => TodoStatus::Pending,
    }
}

pub fn clip(text: &str) -> String {
    text.trim().chars().take(ITEM_CHARS).collect()
}

/* None: not a list; never half a list */
pub fn snapshot(input: &str) -> Option<Vec<TodoItem>> {
    let value: Value = serde_json::from_str(input).ok()?;
    let (entries, text_key) = match (value.get("todos"), value.get("plan")) {
        (Some(todos), _) => (todos.as_array()?, "content"),
        (None, Some(plan)) => (plan.as_array()?, "step"),
        (None, None) => return None,
    };

    let items = entries
        .iter()
        .filter_map(|entry| {
            let text = clip(entry.get(text_key)?.as_str()?);

            (!text.is_empty()).then(|| TodoItem {
                id: None,
                text,
                status: todo_status(entry.get("status")),
            })
        })
        .take(MAX_ITEMS)
        .collect();

    Some(items)
}

/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts */
pub fn plan_explanation(input: &str) -> Option<String> {
    let value: Value = serde_json::from_str(input).ok()?;
    let text = clip(value.get("explanation")?.as_str()?);

    (!text.is_empty()).then_some(text)
}

pub fn id_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}
