use std::time::Duration;

use crate::fake_script::Script;
use crate::fake_stream::{StreamPlan, markdown_tokens, parse_plan, prompt_seed};

pub const MIXED_DIRECTIVE: &str = "[fake:mixed=";

const TOOL_MILLIS: u64 = 600;
const LISTING: &str = "src/queue.ts\nsrc/journal.ts\nsrc/dispatcher.ts\nsrc/cursor.ts\nsrc/snapshot.ts\nsrc/receipt.ts\ntests/queue.test.ts\ntests/journal.test.ts";
const TEST_RUN: &str = "PASS tests/queue.test.ts (12 tests)\nPASS tests/journal.test.ts (9 tests)\n\nTest Files  2 passed (2)\n     Tests  21 passed (21)\n  Duration  1.42s";

/* [fake:mixed=<seconds>@<tokens_per_s>]: a short note, two tools, then markdown */
pub fn mixed_script(started: Script, prompt: &str) -> Option<Script> {
    let Ok(StreamPlan {
        seconds,
        tokens_per_s,
    }) = parse_plan(prompt, MIXED_DIRECTIVE)?
    else {
        return None;
    };
    let count = (seconds * tokens_per_s) as usize;
    let every = Duration::from_secs(1) / tokens_per_s as u32;
    let deltas = markdown_tokens(prompt_seed(prompt), count);

    Some(
        started
            .text("I'll look at the code first.\n\n")
            .tool_call("m0", "Bash", "{\"command\":\"ls src tests\"}")
            .delay_ms(TOOL_MILLIS)
            .tool_result("m0", false, LISTING)
            .tool_call("m1", "Bash", "{\"command\":\"pnpm test --run\"}")
            .delay_ms(TOOL_MILLIS)
            .tool_result("m1", false, TEST_RUN)
            .stream(deltas, every)
            .usage(1, count as u64)
            .completed(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_script::Step;
    use markhor_contract::adapter::AdapterEvent;

    #[test]
    fn mixed_runs_two_tools_then_streams_the_planned_tokens() {
        let script = mixed_script(Script::new(), "go [fake:mixed=2@50]").unwrap();
        let calls = script
            .steps
            .iter()
            .filter(|step| matches!(step, Step::Emit(AdapterEvent::ToolCall { .. })))
            .count();
        let streamed = script.steps.iter().find_map(|step| match step {
            Step::Stream { deltas, .. } => Some(deltas.len()),
            _ => None,
        });

        assert_eq!(calls, 2);
        assert_eq!(streamed, Some(100));
    }

    #[test]
    fn mixed_ignores_prompts_without_a_valid_directive() {
        assert!(mixed_script(Script::new(), "plain").is_none());
        assert!(mixed_script(Script::new(), "[fake:mixed=0@50]").is_none());
    }
}
