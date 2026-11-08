use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness, UsageScope};
use serde_json::Value;

use crate::wire::text_at;

/* None: a message came without usage */
#[derive(Debug, Default)]
pub struct UsageTrack {
    run: Option<Option<TokenCounts>>,
    models: Vec<(String, Option<TokenCounts>)>,
}

impl UsageTrack {
    pub fn message(&mut self, message: &Value) {
        let counts = message.get("usage").and_then(counts);
        let model = model_name(message);

        self.add(counts);

        match self.models.iter_mut().find(|(name, _)| *name == model) {
            Some((_, total)) => *total = sum(*total, counts),
            None => self.models.push((model, counts)),
        }
    }

    /* summaries and tool work bill; no model */
    pub fn unattributed(&mut self, usage: Option<&Value>) {
        let counts = usage.and_then(counts);

        self.add(counts);
    }

    fn add(&mut self, counts: Option<TokenCounts>) {
        self.run = Some(match self.run {
            None => counts,
            Some(total) => sum(total, counts),
        });
    }

    pub fn finish(&self, stats: Option<&Value>) -> Option<Usage> {
        let session = stats.and_then(session_counts);

        if self.run.is_none() && session.is_none() {
            return None;
        }

        let models = self
            .models
            .iter()
            .map(|(model, run)| ModelUsage {
                model: model.clone(),
                run: *run,
                session: None,
            })
            .collect();

        Some(Usage {
            scope: UsageScope::SelfOnly,
            completeness: UsageCompleteness::Complete,
            run: self.run.flatten(),
            session,
            models,
        })
    }
}

fn sum(total: Option<TokenCounts>, more: Option<TokenCounts>) -> Option<TokenCounts> {
    Some(total?.plus(&more?))
}

fn model_name(message: &Value) -> String {
    let provider = text_at(message, "/provider");
    let model = text_at(message, "/model");

    if provider.is_empty() {
        return model.to_owned();
    }

    format!("{provider}/{model}")
}

/* pi's input already excludes cache reads and writes */
fn counts(usage: &Value) -> Option<TokenCounts> {
    let count = |key: &str| usage.get(key).and_then(Value::as_u64);
    let written = count("cacheWrite");
    let hour = count("cacheWrite1h");

    Some(TokenCounts {
        uncached_input_tokens: count("input")?,
        cache_read_tokens: count("cacheRead"),
        cache_write_tokens: written,
        cache_write_5m_tokens: hour.and_then(|hour| written?.checked_sub(hour)),
        cache_write_1h_tokens: hour,
        output_tokens: count("output")?,
        reported_cost_usd: usage.pointer("/cost/total").and_then(Value::as_f64),
    })
}

/* get_session_stats has no 1h split */
fn session_counts(stats: &Value) -> Option<TokenCounts> {
    let tokens = stats.get("tokens")?;
    let count = |key: &str| tokens.get(key).and_then(Value::as_u64);

    Some(TokenCounts {
        uncached_input_tokens: count("input")?,
        cache_read_tokens: count("cacheRead"),
        cache_write_tokens: count("cacheWrite"),
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: count("output")?,
        reported_cost_usd: stats.get("cost").and_then(Value::as_f64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message(model: &str, usage: Value) -> Value {
        json!({ "role": "assistant", "provider": "anthropic", "model": model, "usage": usage })
    }

    fn usage(input: u64, hour: Option<u64>) -> Value {
        let mut usage = json!({
            "input": input, "output": 10, "cacheRead": 100, "cacheWrite": 40,
            "totalTokens": input + 150, "cost": { "total": 0.5 },
        });

        if let Some(hour) = hour {
            usage["cacheWrite1h"] = json!(hour);
        }

        usage
    }

    #[test]
    fn messages_sum_per_run_and_per_model() {
        let mut track = UsageTrack::default();

        track.message(&message("opus", usage(5, Some(30))));
        track.message(&message("opus", usage(7, Some(30))));
        track.message(&message("haiku", usage(1, None)));

        let usage = track.finish(None).unwrap();
        let run = usage.run.unwrap();

        assert_eq!(run.uncached_input_tokens, 13);
        assert_eq!(run.cache_read_tokens, Some(300));
        assert_eq!(run.cache_write_1h_tokens, None, "haiku did not split");
        assert_eq!(run.reported_cost_usd, Some(1.5));
        assert_eq!(usage.models[0].model, "anthropic/opus");
        assert_eq!(usage.models[0].run.unwrap().cache_write_5m_tokens, Some(20));
        assert_eq!(usage.scope, UsageScope::SelfOnly);
    }

    #[test]
    fn a_message_without_usage_makes_the_run_unknown() {
        let mut track = UsageTrack::default();

        track.message(&message("opus", usage(5, None)));
        track.message(&json!({ "role": "assistant", "provider": "anthropic", "model": "opus" }));

        let usage = track.finish(None).unwrap();

        assert_eq!(usage.run, None);
        assert_eq!(usage.models[0].run, None);
    }

    #[test]
    fn session_stats_fill_the_session_total() {
        let stats = json!({
            "tokens": { "input": 50, "output": 9, "cacheRead": 400, "cacheWrite": 5 },
            "cost": 0.45,
        });
        let usage = UsageTrack::default().finish(Some(&stats)).unwrap();
        let session = usage.session.unwrap();

        assert_eq!(usage.run, None);
        assert_eq!(session.uncached_input_tokens, 50);
        assert_eq!(session.cache_write_5m_tokens, None);
        assert_eq!(session.reported_cost_usd, Some(0.45));
        assert!(UsageTrack::default().finish(None).is_none());
    }
}
