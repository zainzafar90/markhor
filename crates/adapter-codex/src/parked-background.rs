use std::collections::HashSet;

use crate::wire::{Message, parse_message, text_at};

#[derive(Default)]
pub struct Background {
    open_items: HashSet<String>,
    pub held: Vec<String>,
}

impl Background {
    pub fn busy(&self) -> bool {
        !self.open_items.is_empty() || !self.held.is_empty()
    }

    /* late output of settled turns: tracked, dropped */
    pub fn observe(&mut self, line: &str) {
        let Ok(Some(message)) = parse_message(line) else {
            return;
        };

        match message {
            Message::ServerRequest { .. } => self.held.push(line.to_owned()),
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
            }
            Message::Response { .. } => {}
        }
    }
}
