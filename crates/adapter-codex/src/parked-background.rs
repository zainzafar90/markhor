use std::collections::HashSet;

use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use serde_json::Value;

use crate::wire::{Message, parse_message, text_at};

#[derive(Default)]
pub struct Background {
    open_items: HashSet<String>,
    commands: Vec<BackgroundTask>,
    pub held: Vec<String>,
}

impl Background {
    pub fn busy(&self) -> bool {
        !self.open_items.is_empty() || !self.held.is_empty()
    }

    /* the open commands, oldest first */
    pub fn commands(&self) -> &[BackgroundTask] {
        &self.commands
    }

    /* late output of settled turns: tracked, dropped; true: commands changed */
    pub fn observe(&mut self, line: &str) -> bool {
        let Ok(Some(message)) = parse_message(line) else {
            return false;
        };

        match message {
            Message::ServerRequest { .. } => {
                self.held.push(line.to_owned());

                false
            }
            Message::Notification { method, params } => {
                let item = match text_at(&params, "/itemId") {
                    "" => text_at(&params, "/item/id"),
                    id => id,
                };

                match method.as_str() {
                    "item/completed" => self.open_items.remove(item),
                    _ if !item.is_empty() => self.open_items.insert(item.to_owned()),
                    _ => false,
                };

                self.track_command(&method, &params)
            }
            Message::Response { .. } => false,
        }
    }

    /* one entry per command item still in progress */
    fn track_command(&mut self, method: &str, params: &Value) -> bool {
        let id = text_at(params, "/item/id");

        if text_at(params, "/item/type") != "commandExecution" || id.is_empty() {
            return false;
        }

        let before = self.commands.len();

        self.commands.retain(|task| task.id != id);

        let open = method == "item/started" && text_at(params, "/item/status") != "completed";

        if open {
            self.commands.push(BackgroundTask {
                id: id.to_owned(),
                kind: BackgroundTaskKind::Command,
                description: text_at(params, "/item/command").to_owned(),
            });
        }

        open || self.commands.len() != before
    }
}

#[cfg(test)]
#[path = "parked-background-tests.rs"]
mod tests;
