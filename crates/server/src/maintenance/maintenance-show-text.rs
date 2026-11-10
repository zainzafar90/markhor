use crate::maintenance::list_text::{cell, table};

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct Message {
    pub role: String,
    pub text: String,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct ChatDetail {
    pub id: String,
    pub title: String,
    pub agent: String,
    pub state: String,
    pub messages: Vec<Message>,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct WorktreeLine {
    pub id: String,
    pub branch: String,
    pub state: String,
    pub path: String,
    pub chat: String,
}

/* keep line breaks, drop other control chars */
fn body(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect()
}

pub fn chat_text(chat: &ChatDetail) -> String {
    let mut lines = vec![
        cell(&chat.title),
        format!("{}  {}  {}", chat.id, chat.state, cell(&chat.agent)),
    ];

    for message in &chat.messages {
        lines.push(format!("\n[{}]\n{}", message.role, body(&message.text)));
    }

    lines.join("\n")
}

pub fn worktrees_text(worktrees: &[WorktreeLine]) -> String {
    if worktrees.is_empty() {
        return "no worktrees".to_owned();
    }

    let rows = worktrees
        .iter()
        .map(|w| {
            vec![
                w.id.clone(),
                w.branch.clone(),
                w.state.clone(),
                w.path.clone(),
                w.chat.clone(),
            ]
        })
        .collect();

    table(&["ID", "BRANCH", "STATE", "PATH", "CHAT"], rows)
}

#[cfg(test)]
#[path = "maintenance-show-tests.rs"]
mod tests;
