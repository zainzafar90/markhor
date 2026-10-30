use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_markdown::markdown_section;
use crate::fake_rng::SeededRng;
use crate::fake_script::Script;
use crate::fake_turn::{Flow, Turn};

pub const STREAM_DIRECTIVE: &str = "[fake:stream=";

const MAX_SECONDS: u64 = 3_600;
const MAX_RATE: u64 = 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamPlan {
    pub seconds: u64,
    pub tokens_per_s: u64,
}

/* [fake:stream=<seconds>@<tokens_per_s>] */
pub fn parse_stream(text: &str) -> Option<Result<StreamPlan, String>> {
    parse_plan(text, STREAM_DIRECTIVE)
}

pub fn parse_plan(text: &str, directive: &str) -> Option<Result<StreamPlan, String>> {
    let rest = &text[text.find(directive)? + directive.len()..];
    let invalid = || format!("{directive}<seconds>@<tokens_per_s>] is malformed");
    let Some(end) = rest.find(']') else {
        return Some(Err(invalid()));
    };
    let Some((seconds, rate)) = rest[..end].split_once('@') else {
        return Some(Err(invalid()));
    };
    let (Ok(seconds), Ok(tokens_per_s)) = (seconds.parse::<u64>(), rate.parse::<u64>()) else {
        return Some(Err(invalid()));
    };

    if !(1..=MAX_SECONDS).contains(&seconds) || !(1..=MAX_RATE).contains(&tokens_per_s) {
        return Some(Err(format!(
            "stream needs 1..={MAX_SECONDS} seconds and 1..={MAX_RATE} tokens/s"
        )));
    }

    Some(Ok(StreamPlan {
        seconds,
        tokens_per_s,
    }))
}

/* FNV-1a, so one prompt always streams the same reply */
pub fn prompt_seed(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/* a token is a word plus its trailing whitespace */
fn push_tokens(tokens: &mut Vec<String>, text: &str, limit: usize) {
    let mut current = String::new();

    for character in text.chars() {
        if tokens.len() == limit {
            return;
        }

        let ends_word = current.chars().last().is_some_and(char::is_whitespace);

        if ends_word && !character.is_whitespace() {
            tokens.push(std::mem::take(&mut current));
        }

        current.push(character);
    }

    if !current.is_empty() && tokens.len() < limit {
        tokens.push(current);
    }
}

pub fn markdown_tokens(seed: u64, count: usize) -> Vec<String> {
    let mut rng = SeededRng::new(seed);
    let mut tokens = Vec::with_capacity(count);
    let mut index = 0;

    while tokens.len() < count {
        push_tokens(&mut tokens, &markdown_section(&mut rng, index), count);
        index += 1;
    }

    tokens
}

pub fn stream_script(started: Script, prompt: &str) -> Option<Script> {
    let plan = match parse_stream(prompt)? {
        Ok(plan) => plan,
        Err(error) => return Some(started.end(TurnEndStatus::Failed, Some(&error))),
    };
    let count = plan.seconds * plan.tokens_per_s;
    let deltas = markdown_tokens(prompt_seed(prompt), count as usize);
    let every = Duration::from_secs(1) / plan.tokens_per_s as u32;

    Some(started.stream(deltas, every).usage(1, count).completed())
}

impl Turn {
    /* interval ticks catch up, so the rate holds */
    pub async fn stream(&mut self, deltas: Vec<String>, every: Duration) -> Flow {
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

            if matches!(self.send(AdapterEvent::TextDelta(delta)).await, Flow::Stop) {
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
    fn the_directive_reads_seconds_and_rate() {
        let plan = StreamPlan {
            seconds: 300,
            tokens_per_s: 80,
        };

        assert_eq!(parse_stream("go [fake:stream=300@80] now"), Some(Ok(plan)));
        assert_eq!(parse_stream("plain prompt"), None);

        for bad in [
            "[fake:stream=300]",
            "[fake:stream=a@80]",
            "[fake:stream=0@80]",
            "[fake:stream=5@80",
        ] {
            assert!(matches!(parse_stream(bad), Some(Err(_))), "{bad}");
        }
    }

    #[test]
    fn tokens_are_exact_seeded_and_rejoin_into_markdown() {
        let tokens = markdown_tokens(prompt_seed("chat 1"), 2_000);
        let text = tokens.concat();

        assert_eq!(tokens.len(), 2_000);
        assert_eq!(tokens, markdown_tokens(prompt_seed("chat 1"), 2_000));
        assert_ne!(tokens, markdown_tokens(prompt_seed("chat 2"), 2_000));
        assert!(text.contains("```rust\n") && text.contains("| Step |"));
        assert!(tokens.iter().all(|token| !token.is_empty()));
    }

    #[test]
    fn the_script_streams_then_completes() {
        let script = stream_script(Script::new(), "[fake:stream=2@40]").unwrap();
        let Some(Step::Stream { deltas, every }) = script.steps.first() else {
            panic!("first step is not a stream: {:?}", script.steps);
        };

        assert_eq!(deltas.len(), 80);
        assert_eq!(*every, Duration::from_millis(25));
        assert!(matches!(
            script.steps.last(),
            Some(Step::Emit(AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }))
        ));
    }

    #[test]
    fn a_malformed_directive_fails_the_turn() {
        let script = stream_script(Script::new(), "[fake:stream=9999@80]").unwrap();

        assert!(matches!(
            script.steps.as_slice(),
            [Step::Emit(AdapterEvent::Ended {
                status: TurnEndStatus::Failed,
                ..
            })]
        ));
    }
}
