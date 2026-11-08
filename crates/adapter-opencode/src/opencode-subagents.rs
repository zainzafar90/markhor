use markhor_contract::chat_settings::Subagents;
use serde_json::{Value, json};

/* OpenCode's own sub-agents use this rule */
fn denial() -> Value {
    json!({ "action": "subagent", "resource": "*", "effect": "deny" })
}

pub fn subagent_rules(subagents: Subagents) -> Vec<Value> {
    match subagents {
        Subagents::On => Vec::new(),
        Subagents::Off => vec![denial()],
    }
}

/* turning sub-agents back on drops our denial */
pub fn retired_rules(subagents: Subagents) -> Vec<Value> {
    match subagents {
        Subagents::On => vec![denial()],
        Subagents::Off => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::with_rules;

    #[test]
    fn switching_adds_or_drops_only_our_denial() {
        let user = json!({ "action": "bash", "resource": "*", "effect": "ask" });
        let off = subagent_rules(Subagents::Off);
        let denied = vec![user.clone(), denial()];

        assert_eq!(subagent_rules(Subagents::On), Vec::<Value>::new());
        assert_eq!(
            with_rules(
                std::slice::from_ref(&user),
                &off,
                &retired_rules(Subagents::Off)
            ),
            Some(denied.clone())
        );
        assert_eq!(
            with_rules(&denied, &off, &retired_rules(Subagents::Off)),
            None
        );
        assert_eq!(
            with_rules(&denied, &[], &retired_rules(Subagents::On)),
            Some(vec![user.clone()])
        );
        assert_eq!(
            with_rules(&[user], &[], &retired_rules(Subagents::On)),
            None
        );
    }
}
