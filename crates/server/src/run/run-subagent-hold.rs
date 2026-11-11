use std::collections::HashMap;

use markhor_contract::subagent_facts::SubagentFacts;
use markhor_contract::subagent_update::SubagentUpdate;

pub type Ready = (String, SubagentFacts);

/* writes on new step or status change */
#[derive(Default)]
pub struct SubagentHold {
    /* the live adapter can stop one alone */
    can_stop: bool,
    known: HashMap<String, SubagentFacts>,
}

impl SubagentHold {
    pub fn new(can_stop: bool) -> Self {
        Self {
            can_stop,
            known: HashMap::new(),
        }
    }

    pub fn push(&mut self, update: &SubagentUpdate) -> Option<Ready> {
        if update.tool_id.is_empty() {
            return None;
        }

        let can_stop = self.can_stop;
        let facts = match self.known.get_mut(&update.tool_id) {
            Some(facts) => {
                let (steps, status) = (facts.steps.clone(), facts.status);

                facts.apply(update);

                if facts.steps == steps && facts.status == status {
                    return None;
                }

                facts
            }
            None => self
                .known
                .entry(update.tool_id.clone())
                .or_insert_with(|| SubagentFacts {
                    can_stop,
                    ..SubagentFacts::started(update)
                }),
        };

        Some((update.tool_id.clone(), facts.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::subagent_update::SubagentStatus;

    fn running(tool: &str, uses: u32) -> SubagentUpdate {
        SubagentUpdate {
            tool_id: "t1".into(),
            task_id: "a1".into(),
            status: SubagentStatus::Running,
            description: String::new(),
            summary: None,
            last_tool: Some(tool.into()),
            tool_uses: uses,
            total_tokens: 1,
        }
    }

    #[test]
    fn facts_carry_the_task_and_the_stop_capability() {
        let first = SubagentHold::new(true).push(&running("Read", 1)).unwrap().1;
        let other = SubagentHold::new(false)
            .push(&running("Read", 1))
            .unwrap()
            .1;

        assert_eq!(first.task_id.as_deref(), Some("a1"));
        assert!(first.can_stop);
        assert!(!other.can_stop);
    }

    #[test]
    fn a_hundred_frames_with_no_new_tool_write_nothing_extra() {
        let mut hold = SubagentHold::default();
        let writes = (0..100)
            .filter_map(|uses| hold.push(&running("Read", uses)))
            .count();

        assert_eq!(writes, 1);
    }

    #[test]
    fn a_new_step_and_an_end_each_write_with_the_latest_counts() {
        let mut hold = SubagentHold::default();
        let mut end = running("Grep", 9);

        hold.push(&running("Read", 1));

        let step = hold.push(&running("Grep", 2)).unwrap();

        end.status = SubagentStatus::Completed;

        let last = hold.push(&end).unwrap();

        assert_eq!((step.1.steps.len(), step.1.tool_uses), (2, 2));
        assert_eq!(
            (last.1.status, last.1.tool_uses),
            (SubagentStatus::Completed, 9)
        );
    }
}
