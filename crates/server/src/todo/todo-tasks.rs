use markhor_contract::todo_list::{TodoItem, TodoStatus};
use serde_json::Value;

use crate::todo::parse::{MAX_ITEMS, clip, id_text, todo_status};

const CREATED: &str = " created successfully: ";
const NO_TASKS: &str = "No tasks found";

fn json(text: &str) -> Option<Value> {
    serde_json::from_str(text).ok()
}

/* the id comes from the result, not the call */
pub fn task_created(input: &str, output: &str, current: &[TodoItem]) -> Option<Vec<TodoItem>> {
    let (id, subject) = match json(output) {
        Some(result) => (
            id_text(result.pointer("/task/id"))?,
            result
                .pointer("/task/subject")
                .and_then(Value::as_str)
                .map(clip),
        ),
        None => created_text(output)?,
    };
    let subject = subject
        .filter(|subject| !subject.is_empty())
        .or_else(|| json(input)?.get("subject")?.as_str().map(clip))?;
    let mut items: Vec<TodoItem> = current
        .iter()
        .filter(|item| item.id.as_deref() != Some(&id))
        .cloned()
        .collect();

    items.push(TodoItem {
        id: Some(id),
        text: subject,
        status: TodoStatus::Pending,
    });
    items.truncate(MAX_ITEMS);

    Some(items)
}

/* "Task #3 created successfully: Write tests" */
fn created_text(output: &str) -> Option<(String, Option<String>)> {
    let rest = &output[output.find("Task #")? + "Task #".len()..];
    let id: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
    let subject = rest
        .find(CREATED)
        .map(|at| clip(rest[at + CREATED.len()..].lines().next().unwrap_or("")));

    (!id.is_empty()).then_some((id, subject))
}

pub fn task_updated(input: &str, output: &str, current: &[TodoItem]) -> Option<Vec<TodoItem>> {
    let input = json(input)?;
    let result = json(output);

    if result.as_ref().and_then(|result| result.get("success")) == Some(&Value::Bool(false)) {
        return None;
    }

    if result.is_none() && !output.trim_start().starts_with("Updated task") {
        return None;
    }

    let id = id_text(input.get("taskId"))?;

    current
        .iter()
        .position(|item| item.id.as_deref() == Some(&id))?;

    let status = input.get("status").and_then(Value::as_str);
    let subject = input.get("subject").and_then(Value::as_str).map(clip);

    let edit = Edit {
        id: &id,
        status,
        subject: subject.filter(|subject| !subject.is_empty()),
    };

    Some(current.iter().filter_map(|item| edit.apply(item)).collect())
}

struct Edit<'a> {
    id: &'a str,
    status: Option<&'a str>,
    subject: Option<String>,
}

impl Edit<'_> {
    /* None: this item was deleted */
    fn apply(&self, item: &TodoItem) -> Option<TodoItem> {
        if item.id.as_deref() != Some(self.id) {
            return Some(item.clone());
        }

        if self.status == Some("deleted") {
            return None;
        }

        Some(TodoItem {
            id: item.id.clone(),
            text: self.subject.clone().unwrap_or_else(|| item.text.clone()),
            status: self.status.map_or(item.status, |status| {
                todo_status(Some(&Value::from(status)))
            }),
        })
    }
}

/* the whole store: JSON tasks, or "#1 [pending] Subject" lines */
pub fn task_listed(output: &str) -> Option<Vec<TodoItem>> {
    if let Some(result) = json(output) {
        let tasks = result.get("tasks")?.as_array()?;

        return Some(
            tasks
                .iter()
                .filter_map(|task| {
                    Some(TodoItem {
                        id: Some(id_text(task.get("id"))?),
                        text: clip(task.get("subject")?.as_str()?),
                        status: todo_status(task.get("status")),
                    })
                })
                .take(MAX_ITEMS)
                .collect(),
        );
    }

    if output.trim() == NO_TASKS {
        return Some(Vec::new());
    }

    let items: Vec<TodoItem> = output
        .lines()
        .filter_map(listed_line)
        .take(MAX_ITEMS)
        .collect();

    (!items.is_empty() || output.trim().is_empty()).then_some(items)
}

fn listed_line(line: &str) -> Option<TodoItem> {
    let rest = line.trim().strip_prefix('#')?;
    let (id, rest) = rest.split_once(char::is_whitespace)?;
    let rest = rest.trim_start().strip_prefix('[')?;
    let (status, subject) = rest.split_once(']')?;
    let id = id.trim_end_matches(['.', ':']);

    Some(TodoItem {
        id: Some(id.to_owned()),
        text: clip(subject),
        status: todo_status(Some(&Value::from(status))),
    })
}
