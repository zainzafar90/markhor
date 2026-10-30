use std::path::PathBuf;

use markhor_contract::chat_settings::Subagents;
use serde_json::json;

use crate::launch::SUBAGENT_TOOLS;

/* deny rules beat any allow rule */
pub(crate) fn permission_args(roots: &[PathBuf], subagents: Subagents) -> Vec<String> {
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

    if deny.is_empty() {
        return args;
    }

    args.push("--settings".to_owned());
    args.push(json!({ "permissions": { "deny": deny } }).to_string());

    args
}
