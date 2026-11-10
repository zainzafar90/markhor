use std::path::PathBuf;

use markhor_contract::chat_settings::Subagents;
use serde_json::{Map, Value, json};

use crate::launch::SUBAGENT_TOOLS;

/* one --settings: Claude keeps only the last */
pub(crate) fn permission_args(
    roots: &[PathBuf],
    subagents: Subagents,
    mut settings: Map<String, Value>,
) -> Vec<String> {
    let mut args = Vec::new();
    let mut deny = Vec::new();

    for root in roots {
        let root = root.display().to_string();

        deny.push(format!("Edit(/{root}/**)"));
        args.push("--add-dir".to_owned());
        args.push(root);
    }

    if subagents == Subagents::Off {
        deny.extend(SUBAGENT_TOOLS.map(str::to_owned));
    }

    /* deny rules beat any allow rule */
    if !deny.is_empty() {
        settings.insert("permissions".to_owned(), json!({ "deny": deny }));
    }

    if settings.is_empty() {
        return args;
    }

    args.push("--settings".to_owned());
    args.push(Value::Object(settings).to_string());

    args
}
