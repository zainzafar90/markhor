use markhor_contract::block::{Block, BlockKind};

use crate::dispatch::active_runs::ActiveRuns;

/* a sub-agent can outlive its run's stop channel */
pub fn gate_can_stop(blocks: &mut [Block], runs: &ActiveRuns) {
    for block in blocks {
        let (Some(run_id), BlockKind::Tool { facts, .. }) = (block.run_id, &mut block.kind) else {
            continue;
        };

        if let Some(subagent) = facts.subagent.as_mut() {
            subagent.can_stop = subagent.can_stop && runs.takes_stops(run_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::ids::{BlockId, RunId};
    use markhor_contract::subagent_facts::SubagentFacts;
    use markhor_contract::subagent_update::SubagentStatus;
    use markhor_contract::tool_facts::ToolFacts;
    use tokio::sync::mpsc;

    use super::*;

    fn block(run_id: RunId) -> Block {
        let subagent = SubagentFacts {
            status: SubagentStatus::Running,
            tool_uses: 0,
            total_tokens: 0,
            summary: None,
            steps: Vec::new(),
            task_id: Some("t1".into()),
            can_stop: true,
        };

        Block {
            block_id: BlockId("b".into()),
            ordinal: 1,
            command_id: None,
            run_id: Some(run_id),
            rewound: None,
            kind: BlockKind::Tool {
                tool_id: "c".into(),
                name: "Agent".into(),
                input_preview: String::new(),
                input_blob_id: None,
                is_error: None,
                output_preview: None,
                blob_id: None,
                facts: ToolFacts {
                    subagent: Some(Box::new(subagent)),
                    ..ToolFacts::default()
                },
                images: Vec::new(),
            },
        }
    }

    fn can_stop(block: &Block) -> bool {
        match &block.kind {
            BlockKind::Tool { facts, .. } => facts.subagent.as_ref().unwrap().can_stop,
            _ => unreachable!(),
        }
    }

    #[test]
    fn can_stop_follows_the_live_stop_channel() {
        let runs = ActiveRuns::default();
        let run = RunId::new_v7();
        let (stops, inbox) = mpsc::channel::<String>(1);
        let mut blocks = [block(run)];

        runs.register(run);
        runs.attach_stops(run, Some(stops));
        gate_can_stop(&mut blocks, &runs);
        assert!(can_stop(&blocks[0]));

        drop(inbox);
        gate_can_stop(&mut blocks, &runs);
        assert!(!can_stop(&blocks[0]));
    }

    #[test]
    fn an_ended_run_cannot_stop() {
        let mut blocks = [block(RunId::new_v7())];

        gate_can_stop(&mut blocks, &ActiveRuns::default());
        assert!(!can_stop(&blocks[0]));
    }
}
