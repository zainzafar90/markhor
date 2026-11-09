use std::sync::{Mutex, MutexGuard, PoisonError};

use markhor_contract::acp_agent::{AcpAgentReach, AcpAgentStatus};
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

const VERSION_MAX: usize = 64;
const FAILURE_MAX: usize = 200;

fn bounded(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

#[derive(Default)]
struct State {
    caps: Option<Capabilities>,
    status: Option<AcpAgentStatus>,
}

/* latest initialize reply wins */
#[derive(Default)]
pub struct Learned(Mutex<State>);

impl Learned {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn record(&self, init: &AgentCaps) {
        let mut state = self.state();

        state.caps = Some(from_init(init));
        state.status = Some(AcpAgentStatus {
            reach: AcpAgentReach::Reachable,
            version: init
                .agent_version
                .as_deref()
                .map(|version| bounded(version, VERSION_MAX))
                .filter(|version| !version.is_empty()),
            failure: None,
        });
    }

    /* spawn or initialize failed; learned caps stay */
    pub fn record_failure(&self, reason: &str) {
        self.state().status = Some(AcpAgentStatus {
            reach: AcpAgentReach::Failed,
            version: None,
            failure: Some(bounded(reason, FAILURE_MAX)),
        });
    }

    pub fn get(&self) -> Capabilities {
        self.state().caps.unwrap_or_else(fixed)
    }

    pub fn status(&self) -> AcpAgentStatus {
        self.state().status.clone().unwrap_or(AcpAgentStatus {
            reach: AcpAgentReach::Untried,
            version: None,
            failure: None,
        })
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

    #[test]
    fn status_is_untried_then_reachable_with_the_reported_version() {
        let learned = Learned::default();

        assert_eq!(learned.status().reach, AcpAgentReach::Untried);

        let mut caps = init(json!(null));

        caps.agent_version = Some("1.2.3".to_owned());
        learned.record(&caps);

        let status = learned.status();

        assert_eq!(status.reach, AcpAgentReach::Reachable);
        assert_eq!(status.version.as_deref(), Some("1.2.3"));
    }

    #[test]
    fn a_failure_is_bounded_and_the_next_initialize_clears_it() {
        let learned = Learned::default();

        learned.record_failure(&format!("bad\n{}", "x".repeat(500)));

        let status = learned.status();

        assert_eq!(status.reach, AcpAgentReach::Failed);
        assert_eq!(status.failure.map(|text| text.chars().count()), Some(200));

        learned.record(&init(json!(null)));

        assert_eq!(learned.status().failure, None);
    }
}
