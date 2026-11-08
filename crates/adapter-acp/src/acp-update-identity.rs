use serde_json::{Value, json};

use crate::acp_tool::{diff_of, tool_name_and_input};

/* fields that name and shape a tool */
const KEYS: [&str; 4] = ["kind", "title", "rawInput", "locations"];

/* each update replaces only the fields it carries */
#[derive(Debug, Default)]
pub(crate) struct Identity {
    fields: Value,
    bytes: usize,
}

impl Identity {
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    pub(crate) fn absorb(&mut self, update: &Value) {
        if !self.fields.is_object() {
            self.fields = json!({});
        }

        for key in KEYS {
            if let Some(value) = update.get(key).filter(|value| !value.is_null()) {
                self.fields[key] = value.clone();
            }
        }

        if let Some((path, _)) = diff_of(update) {
            self.fields["content"] = json!([{ "type": "diff", "path": path }]);
        }

        self.bytes = self.fields.to_string().len();
    }

    pub(crate) fn merge(&mut self, update: &Value) -> Option<(String, String)> {
        let before = tool_name_and_input(&self.fields);

        self.absorb(update);

        let after = tool_name_and_input(&self.fields);

        (before != after).then_some(after)
    }

    pub(crate) fn release(&mut self) -> usize {
        self.fields = Value::Null;

        std::mem::take(&mut self.bytes)
    }
}

#[cfg(test)]
#[path = "acp-update-identity-tests.rs"]
mod tests;
