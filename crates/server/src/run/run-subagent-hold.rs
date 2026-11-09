use std::collections::HashMap;
use std::time::Duration;

use markhor_contract::subagent_facts::SubagentFacts;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use tokio::time::Instant;

pub const WRITE_INTERVAL: Duration = Duration::from_millis(500);

pub type Ready = (String, SubagentFacts);

struct Trail {
    facts: SubagentFacts,
    written_at: Instant,
    dirty: bool,
}

/* running progress writes at most once per interval per call */
#[derive(Default)]
pub struct SubagentHold {
    trails: HashMap<String, Trail>,
}

impl SubagentHold {
    pub fn push(&mut self, update: &SubagentUpdate, now: Instant) -> Option<Ready> {
        if update.tool_id.is_empty() {
            return None;
        }

        let trail = self
            .trails
            .entry(update.tool_id.clone())
            .and_modify(|known| known.facts.apply(update))
            .or_insert_with(|| Trail {
                facts: SubagentFacts::started(update),
                written_at: now.checked_sub(WRITE_INTERVAL).unwrap_or(now),
                dirty: true,
            });

        trail.dirty = true;

        let ended = update.status != SubagentStatus::Running;

        if !ended && now.duration_since(trail.written_at) < WRITE_INTERVAL {
            return None;
        }

        Some(write(&update.tool_id, trail, now))
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.trails
            .values()
            .filter(|trail| trail.dirty)
            .map(|trail| trail.written_at + WRITE_INTERVAL)
            .min()
    }

    pub fn take_due(&mut self, now: Instant) -> Vec<Ready> {
        self.trails
            .iter_mut()
            .filter(|(_, trail)| trail.dirty && trail.written_at + WRITE_INTERVAL <= now)
            .map(|(tool_id, trail)| write(tool_id, trail, now))
            .collect()
    }

    /* the run is ending: nothing stays held */
    pub fn take_all(&mut self, now: Instant) -> Vec<Ready> {
        self.trails
            .iter_mut()
            .filter(|(_, trail)| trail.dirty)
            .map(|(tool_id, trail)| write(tool_id, trail, now))
            .collect()
    }
}

fn write(tool_id: &str, trail: &mut Trail, now: Instant) -> Ready {
    trail.dirty = false;
    trail.written_at = now;

    (tool_id.to_owned(), trail.facts.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(tool: &str) -> SubagentUpdate {
        SubagentUpdate {
            tool_id: "t1".into(),
            task_id: "a1".into(),
            status: SubagentStatus::Running,
            description: String::new(),
            summary: None,
            last_tool: Some(tool.into()),
            tool_uses: 1,
            total_tokens: 1,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn rapid_progress_is_held_then_written_once_with_every_step() {
        let mut hold = SubagentHold::default();
        let start = Instant::now();

        assert!(hold.push(&running("Read"), start).is_some());
        assert!(hold.push(&running("Grep"), start).is_none());
        assert!(hold.push(&running("Edit"), start).is_none());
        assert_eq!(hold.deadline(), Some(start + WRITE_INTERVAL));
        assert!(hold.take_due(start).is_empty());

        let due = hold.take_due(start + WRITE_INTERVAL);

        assert_eq!(due[0].1.steps, ["Read", "Grep", "Edit"]);
        assert_eq!(hold.deadline(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_writes_at_once() {
        let mut hold = SubagentHold::default();
        let start = Instant::now();
        let mut end = running("Read");

        hold.push(&running("Read"), start);

        end.status = SubagentStatus::Completed;

        assert!(hold.push(&end, start).is_some());
    }
}
