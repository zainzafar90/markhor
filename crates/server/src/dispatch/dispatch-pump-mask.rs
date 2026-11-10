use std::collections::HashMap;

use markhor_contract::adapter::AdapterEvent;

use super::Pump;
use crate::op_error::OpError;
use crate::secrets::mask_stream::SecretMask;

/* agent output masked before journal, blobs or live */
#[derive(Default)]
pub(super) struct AgentMask {
    base: SecretMask,
    text: SecretMask,
    reasoning: SecretMask,
    tools: HashMap<String, SecretMask>,
}

impl AgentMask {
    pub(super) fn new(hidden: &[String]) -> Self {
        let base = SecretMask::new(hidden, 1);

        Self {
            text: base.fresh(),
            reasoning: base.fresh(),
            base,
            tools: HashMap::new(),
        }
    }

    /* held text goes first, keeping order */
    pub(super) fn event(&mut self, event: AdapterEvent) -> Vec<AdapterEvent> {
        if self.base.is_empty() {
            return vec![event];
        }

        match event {
            AdapterEvent::TextDelta(text) => {
                let mut out = held(&mut self.reasoning, AdapterEvent::ReasoningDelta);

                out.extend(shown(self.text.push_text(&text), AdapterEvent::TextDelta));
                out
            }
            AdapterEvent::ReasoningDelta(text) => {
                let mut out = held(&mut self.text, AdapterEvent::TextDelta);

                out.extend(shown(
                    self.reasoning.push_text(&text),
                    AdapterEvent::ReasoningDelta,
                ));
                out
            }
            AdapterEvent::ToolOutput {
                tool_id,
                delta,
                replace,
            } => {
                if replace {
                    self.tools.remove(&tool_id);
                }

                let stream = self
                    .tools
                    .entry(tool_id.clone())
                    .or_insert_with(|| self.base.fresh());

                vec![AdapterEvent::ToolOutput {
                    delta: stream.push_text(&delta),
                    tool_id,
                    replace,
                }]
            }
            other => {
                let mut out = self.drain();

                out.push(self.whole(other));
                out
            }
        }
    }

    pub(super) fn drain(&mut self) -> Vec<AdapterEvent> {
        let mut out = held(&mut self.text, AdapterEvent::TextDelta);

        out.extend(held(&mut self.reasoning, AdapterEvent::ReasoningDelta));
        out
    }

    fn whole(&mut self, mut event: AdapterEvent) -> AdapterEvent {
        let mask = |text: &mut String| *text = self.base.whole(text);

        match &mut event {
            AdapterEvent::ToolCall { input, .. } | AdapterEvent::ToolUpdate { input, .. } => {
                mask(input)
            }
            AdapterEvent::ToolResult {
                tool_id, output, ..
            } => {
                mask(output);
                self.tools.remove(tool_id.as_str());
            }
            AdapterEvent::ApprovalRequested { summary, .. } => mask(summary),
            AdapterEvent::QuestionAsked { questions, .. } => {
                for question in questions {
                    mask(&mut question.header);
                    mask(&mut question.question);
                    question.options.iter_mut().for_each(|option| {
                        mask(&mut option.label);
                        mask(&mut option.description);
                    });
                }
            }
            AdapterEvent::Subagent(update) => {
                mask(&mut update.description);
                update.summary.iter_mut().for_each(mask);
                update.last_tool.iter_mut().for_each(mask);
            }
            AdapterEvent::Notice(notice) => mask(&mut notice.text),
            AdapterEvent::Ended { error, .. } => error.iter_mut().for_each(mask),
            _ => {}
        }

        event
    }
}

fn held(stream: &mut SecretMask, wrap: fn(String) -> AdapterEvent) -> Vec<AdapterEvent> {
    shown(stream.finish_text(), wrap)
}

fn shown(text: String, wrap: fn(String) -> AdapterEvent) -> Vec<AdapterEvent> {
    match text.is_empty() {
        true => Vec::new(),
        false => vec![wrap(text)],
    }
}

impl Pump<'_> {
    pub(super) async fn apply_held(&mut self) -> Result<(), OpError> {
        for event in self.mask.drain() {
            self.apply(event).await?;
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "dispatch-pump-mask-tests.rs"]
mod tests;
