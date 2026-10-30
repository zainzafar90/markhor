use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;

use crate::fake_script::Script;
use crate::fake_stream::{StreamPlan, markdown_tokens, parse_plan, prompt_seed};
use crate::fake_turn::{Flow, Turn};

pub const WORK_DIRECTIVE: &str = "[fake:work=";

const CYCLE_SECONDS: u64 = 3;
const TOOL_MILLIS: u64 = 800;
const WORDS_PER_PARAGRAPH: usize = 24;

/* headed paragraphs, so the activity line has a heading to show */
fn thought_tokens(seed: u64, count: usize, cycle: u64) -> Vec<String> {
    let words = markdown_tokens(seed.wrapping_add(cycle), count);
    let mut tokens = Vec::with_capacity(count + count / WORDS_PER_PARAGRAPH * 2);

    for (at, word) in words.into_iter().enumerate() {
        if at % WORDS_PER_PARAGRAPH == 0 {
            tokens.push(format!("\n\n**Checking part {cycle}.{at}**\n\n"));
        }

        tokens.push(word);
    }

    tokens
}

/* [fake:work=<seconds>@<tokens_per_s>]: thinking, then a tool, in cycles */
pub fn work_script(started: Script, prompt: &str) -> Option<Script> {
    let Ok(StreamPlan {
        seconds,
        tokens_per_s,
    }) = parse_plan(prompt, WORK_DIRECTIVE)?
    else {
        return None;
    };
    let seed = prompt_seed(prompt);
    let every = Duration::from_secs(1) / tokens_per_s as u32;
    let thinking = ((CYCLE_SECONDS - 1) * tokens_per_s) as usize;
    let mut script = started;

    for cycle in 0..seconds.div_ceil(CYCLE_SECONDS) {
        let tool = format!("w{cycle}");
        let input = format!("{{\"command\":\"pnpm test --filter part-{cycle}\"}}");

        script = script
            .think(thought_tokens(seed, thinking, cycle), every)
            .tool_call(&tool, "Bash", &input)
            .delay_ms(TOOL_MILLIS)
            .tool_result(&tool, false, "ok");
    }

    Some(script.text("done").completed())
}

impl Turn {
    pub async fn think(&mut self, deltas: Vec<String>, every: Duration) -> Flow {
        let mut ticks = tokio::time::interval(every);

        for delta in deltas {
            let tick = ticks.tick();

            if matches!(
                self.wait_or_interrupt(async {
                    tick.await;
                })
                .await,
                Flow::Stop
            ) {
                return Flow::Stop;
            }

            if matches!(
                self.send(AdapterEvent::ReasoningDelta(delta)).await,
                Flow::Stop
            ) {
                return Flow::Stop;
            }
        }

        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_script::Step;

    #[test]
    fn work_alternates_headed_thinking_with_running_tools() {
        let script = work_script(Script::new(), "[fake:work=6@50]").unwrap();
        let thinking: Vec<_> = script
            .steps
            .iter()
            .filter_map(|step| match step {
                Step::Think { deltas, .. } => Some(deltas.concat()),
                _ => None,
            })
            .collect();
        let calls = script
            .steps
            .iter()
            .filter(|step| matches!(step, Step::Emit(AdapterEvent::ToolCall { .. })))
            .count();

        assert_eq!(thinking.len(), 2);
        assert_eq!(calls, 2);
        assert!(thinking[0].contains("**Checking part 0."));
    }

    #[test]
    fn work_ignores_prompts_without_a_valid_directive() {
        assert!(work_script(Script::new(), "plain").is_none());
        assert!(work_script(Script::new(), "[fake:work=0@50]").is_none());
    }
}
