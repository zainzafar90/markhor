use std::sync::{Mutex, PoisonError};

use markhor_contract::adapter::Capabilities;

use crate::acp_init::AgentCaps;

/* ACP has no steer; Markhor sends no session/fork */
pub fn fixed() -> Capabilities {
    Capabilities {
        steer: false,
        interrupt: true,
        model_in_place: false,
        fork: false,
        references: false,
    }
}

/* models at initialize switch in place */
pub fn from_init(init: &AgentCaps) -> Capabilities {
    Capabilities {
        model_in_place: init.advertises_models(),
        ..fixed()
    }
}

/* latest initialize reply wins */
#[derive(Default)]
pub struct Learned(Mutex<Option<Capabilities>>);

impl Learned {
    pub fn record(&self, init: &AgentCaps) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(from_init(init));
    }

    pub fn get(&self) -> Capabilities {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or_else(fixed)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn init(meta: serde_json::Value) -> AgentCaps {
        crate::acp_init::parse_init(&json!({ "protocolVersion": 1, "_meta": meta })).unwrap()
    }

    #[test]
    fn unknown_until_an_initialize_is_seen() {
        assert_eq!(Learned::default().get(), fixed());
    }

    #[test]
    fn an_agent_listing_models_at_initialize_switches_in_place() {
        let learned = Learned::default();

        learned.record(&init(json!({ "modelState": { "currentModelId": "a" } })));

        assert!(learned.get().model_in_place);
        assert!(!learned.get().steer);
    }

    #[test]
    fn the_latest_initialize_wins() {
        let learned = Learned::default();

        learned.record(&init(json!({ "modelState": {} })));
        learned.record(&init(json!(null)));

        assert!(!learned.get().model_in_place);
    }
}
