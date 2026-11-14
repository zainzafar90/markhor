use markhor_contract::adapter::AdapterNote;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;

use crate::agent_process::Carry;
use crate::content::{tool_images, tool_output};
use crate::parked_observe::{Observed, WakeReplies};
use crate::wire::MessageFrame;

/* the self-started burst; its id is the step run */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Burst {
    pub id: Option<RunId>,
    open: Vec<String>,
}

impl Burst {
    pub fn start(&mut self) {
        self.id = Some(RunId::new_v7());
    }

    /* sub-agent frames stay inside their card */
    pub fn calls(&mut self, message: &MessageFrame) -> Vec<ParkedStep> {
        if message.parent_tool_use_id.is_some() {
            return Vec::new();
        }

        let calls: Vec<ParkedStep> = message
            .message
            .blocks()
            .into_iter()
            .filter(|block| block.kind == "tool_use")
            .map(|block| ParkedStep::Call {
                tool_id: block.id,
                name: block.name,
                input: block.input.to_string(),
            })
            .collect();

        for call in &calls {
            if let ParkedStep::Call { tool_id, .. } = call {
                self.open.push(tool_id.clone());
            }
        }

        calls
    }

    /* only calls this burst opened */
    pub fn results(&mut self, message: &MessageFrame) -> Vec<ParkedStep> {
        if message.parent_tool_use_id.is_some() {
            return Vec::new();
        }

        message
            .message
            .blocks()
            .into_iter()
            .filter(|block| block.kind == "tool_result")
            .filter(|block| self.close(&block.tool_use_id))
            .map(|block| ParkedStep::Result {
                images: tool_images(&block.content),
                output: tool_output(&block.content),
                is_error: block.is_error.unwrap_or(false),
                tool_id: block.tool_use_id,
            })
            .collect()
    }

    /* open calls end without their result */
    pub fn interrupt(&mut self) -> Vec<ParkedStep> {
        self.open.drain(..).map(ParkedStep::interrupted).collect()
    }

    fn close(&mut self, tool_id: &str) -> bool {
        let before = self.open.len();

        self.open.retain(|open| open != tool_id);

        self.open.len() != before
    }
}

impl WakeReplies {
    /* the burst ends here; open steps never finish */
    pub async fn interrupt(&self, carry: &mut Carry) {
        let observed = Observed {
            steps: carry.burst.interrupt(),
            burst: carry.burst.id,
            ..Observed::default()
        };

        self.send(observed).await;
    }
}

pub fn step_notes(
    conversation_id: ConversationId,
    burst: Option<RunId>,
    steps: Vec<ParkedStep>,
) -> Vec<AdapterNote> {
    let Some(burst_id) = burst else {
        if !steps.is_empty() {
            tracing::error!(%conversation_id, "parked steps without a burst dropped");
        }

        return Vec::new();
    };

    steps
        .into_iter()
        .map(|step| AdapterNote::ParkedStep {
            conversation_id,
            burst_id,
            step,
        })
        .collect()
}

#[cfg(test)]
#[path = "parked-burst-tests.rs"]
mod tests;
