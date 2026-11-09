use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::harness::Harness;
use crate::ids::{ConversationId, ProjectId};
use crate::write::ConversationMode;

pub const MIN_EVERY_MINUTES: u32 = 15;
pub const MAX_EVERY_MINUTES: u32 = 10_080;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Schedule {
    /* local YYYY-MM-DDTHH:MM */
    Once { at: String },
    /* weekdays: 0 is Sunday, empty is daily */
    AtTime { time: String, weekdays: Vec<u8> },
    Every { minutes: u32 },
}

/* no mode field: runs never raise it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScheduleTarget {
    Chat {
        conversation_id: ConversationId,
    },
    NewChat {
        project_id: ProjectId,
        mode: ConversationMode,
        #[serde(default)]
        harness: Option<Harness>,
        /* acp only: which configured agent */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acp_agent: Option<AcpAgentId>,
        #[serde(default)]
        model: Option<String>,
        #[serde(default)]
        effort: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_schedule_kind_the_server_does_not_know_is_refused() {
        let cron = serde_json::json!({"kind": "cron", "expr": "* * * * *"});

        assert!(serde_json::from_value::<Schedule>(cron).is_err());
    }

    #[test]
    fn a_target_carrying_a_permission_mode_is_refused() {
        let target = serde_json::json!({
            "kind": "new_chat",
            "project_id": "01920000-0000-7000-8000-000000001001",
            "mode": "in_folder",
            "permission_mode": "full_access"
        });

        assert!(serde_json::from_value::<ScheduleTarget>(target).is_err());
    }
}
