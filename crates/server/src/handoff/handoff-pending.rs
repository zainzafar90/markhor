use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::handoff::{ControlSet, PendingSwitch};
use serde::{Deserialize, Serialize};

use crate::op_error::OpError;

/* the pick plus the divider a failed first attempt already wrote */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPending {
    #[serde(flatten)]
    pub switch: PendingSwitch,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divider: Option<String>,
    /* set by hand since the pick; caps what a later pick restores */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_mode: Option<PermissionMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_plan: Option<PlanMode>,
}

impl StoredPending {
    pub fn new(switch: PendingSwitch) -> Self {
        Self {
            switch,
            divider: None,
            chosen_mode: None,
            chosen_plan: None,
        }
    }

    /* the controls the last turn ran with, under what the person lowered since */
    pub fn baseline_controls(&self) -> ControlSet {
        let mut controls = self.switch.from_controls.clone();

        if let Some(chosen) = self
            .chosen_mode
            .filter(|mode| mode.rank() < controls.permission_mode.rank())
        {
            controls.permission_mode = chosen;
        }

        if self.chosen_plan == Some(PlanMode::On) {
            controls.plan = PlanMode::On;
        }

        controls
    }
}

pub fn encode(pending: Option<&StoredPending>) -> Result<Option<String>, OpError> {
    Ok(pending.map(serde_json::to_string).transpose()?)
}

pub fn decode(stored: Option<&str>) -> Result<Option<StoredPending>, OpError> {
    Ok(stored.map(serde_json::from_str).transpose()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::agent_controls::{PermissionMode, PlanMode};
    use markhor_contract::handoff::{AgentRef, ControlSet, SwitchKind};
    use markhor_contract::harness::Harness;

    fn pending() -> StoredPending {
        StoredPending::new(PendingSwitch {
            from: AgentRef {
                harness: Harness::Claude,
                acp_agent: None,
                model: "opus".to_owned(),
                account: None,
            },
            from_controls: ControlSet {
                permission_mode: PermissionMode::Auto,
                plan: PlanMode::On,
                effort: "high".to_owned(),
            },
            kind: SwitchKind::Switched,
            resumes: false,
            mode_note: None,
            moved_from: None,
        })
    }

    #[test]
    fn a_stored_pick_reads_back_with_its_divider() {
        let mut stored = pending();

        stored.divider = Some("handoff:abc".to_owned());

        let text = encode(Some(&stored)).unwrap();
        let back = decode(text.as_deref()).unwrap();

        assert_eq!(back, Some(stored));
    }

    #[test]
    fn no_pick_is_no_column_and_a_broken_column_is_an_error() {
        assert_eq!(encode(None).unwrap(), None);
        assert_eq!(decode(None).unwrap(), None);
        assert!(decode(Some("{")).is_err());
    }

    #[test]
    fn the_public_pick_reads_the_stored_json_without_the_divider() {
        let mut stored = pending();

        stored.divider = Some("handoff:abc".to_owned());

        let text = encode(Some(&stored)).unwrap().unwrap();
        let public: PendingSwitch = serde_json::from_str(&text).unwrap();

        assert_eq!(public, stored.switch);
    }
}
