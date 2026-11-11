use serde::{Deserialize, Serialize};

use crate::subagent_update::{SubagentStatus, SubagentUpdate};

pub const STEPS_LIMIT: usize = 50;

/* rides the Agent call's facts */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentFacts {
    pub status: SubagentStatus,
    #[serde(default)]
    pub tool_uses: u32,
    #[serde(default)]
    pub total_tokens: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /* tool names in order, newest 50 kept */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    /* the agent's id for it; what a stop names */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /* the live adapter can stop this one alone */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_stop: bool,
}

impl SubagentFacts {
    pub fn started(update: &SubagentUpdate) -> Self {
        let mut facts = Self {
            status: update.status,
            tool_uses: 0,
            total_tokens: 0,
            summary: None,
            steps: Vec::new(),
            task_id: Some(update.task_id.clone()).filter(|id| !id.is_empty()),
            can_stop: false,
        };

        facts.apply(update);

        facts
    }

    /* a repeated tool name is one step */
    pub fn apply(&mut self, update: &SubagentUpdate) {
        self.status = update.status;
        self.tool_uses = update.tool_uses;
        self.total_tokens = update.total_tokens;

        if update.summary.is_some() {
            self.summary.clone_from(&update.summary);
        }

        let Some(tool) = update.last_tool.as_ref() else {
            return;
        };

        if self.steps.last() == Some(tool) {
            return;
        }

        self.steps.push(tool.clone());

        if self.steps.len() > STEPS_LIMIT {
            self.steps.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(last_tool: &str, status: SubagentStatus) -> SubagentUpdate {
        SubagentUpdate {
            tool_id: "t".into(),
            task_id: "a".into(),
            status,
            description: String::new(),
            summary: None,
            last_tool: Some(last_tool.into()),
            tool_uses: 1,
            total_tokens: 2,
        }
    }

    #[test]
    fn the_newest_fifty_steps_are_kept() {
        let mut facts = SubagentFacts::started(&update("Tool0", SubagentStatus::Running));

        for index in 1..60 {
            facts.apply(&update(&format!("Tool{index}"), SubagentStatus::Running));
        }

        assert_eq!(facts.steps.len(), STEPS_LIMIT);
        assert_eq!(facts.steps[0], "Tool10");
        assert_eq!(facts.steps[49], "Tool59");
    }

    #[test]
    fn a_repeated_tool_is_one_step_and_the_end_keeps_the_summary() {
        let mut facts = SubagentFacts::started(&update("Read", SubagentStatus::Running));
        let mut end = update("Read", SubagentStatus::Completed);

        end.summary = Some("done".into());
        facts.apply(&end);
        facts.apply(&update("Read", SubagentStatus::Completed));

        assert_eq!(facts.steps, ["Read"]);
        assert_eq!(facts.summary.as_deref(), Some("done"));
    }
}
