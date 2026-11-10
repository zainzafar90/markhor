use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};

use crate::ffi::ffi_records_suggest::Suggestion;

const LIMIT: usize = 20;
const NAME_WEIGHT: u32 = 10;

pub fn subsequence(field: &str, token: &str) -> bool {
    let mut want = token.chars().peekable();

    for c in field.chars() {
        if want.peek() == Some(&c) {
            want.next();
        }
    }

    want.peek().is_none()
}

/* name first, description second, 0 excludes */
fn score(command: &AgentCommand, query: &str) -> u32 {
    let token = query.to_lowercase();
    let name = command.name.to_lowercase();

    if token.is_empty() {
        return 1;
    }

    if name.starts_with(&token) {
        return 3 * NAME_WEIGHT;
    }

    if name.contains(&token) {
        return 2 * NAME_WEIGHT;
    }

    let described = command
        .description
        .as_ref()
        .is_some_and(|text| text.to_lowercase().contains(&token));

    match (described, subsequence(&name, &token)) {
        (true, _) => 2,
        (false, true) => 1,
        (false, false) => 0,
    }
}

/* commands only at the start; skills anywhere */
pub fn slash_suggestions(
    commands: &[AgentCommand],
    query: &str,
    at_start: bool,
) -> Vec<Suggestion> {
    let mut ranked: Vec<(u32, &AgentCommand)> = commands
        .iter()
        .filter(|command| at_start || command.kind == AgentCommandKind::Skill)
        .map(|command| (score(command, query), command))
        .filter(|(found, _)| *found > 0)
        .collect();

    ranked.sort_by_key(|(found, _)| std::cmp::Reverse(*found));

    ranked
        .into_iter()
        .take(LIMIT)
        .map(|(_, command)| Suggestion {
            label: format!("/{}", command.name),
            detail: command.description.clone(),
            insert: format!("/{} ", command.name),
            folder: false,
        })
        .collect()
}

#[cfg(test)]
#[path = "chat-suggest-slash-tests.rs"]
mod tests;
