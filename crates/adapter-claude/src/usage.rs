use std::collections::{BTreeMap, BTreeSet};

use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness, UsageScope};
use serde::Deserialize;

use crate::null_default::null_default;
use crate::wire::ResultFrame;

/* main loop only; input excludes cache */
#[derive(Debug, Default, Deserialize)]
pub struct UsageBody {
    #[serde(default, deserialize_with = "null_default")]
    pub input_tokens: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    pub cache_creation_input_tokens: Option<u64>,
    #[serde(default)]
    pub cache_creation: Option<CacheCreation>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CacheCreation {
    #[serde(default)]
    pub ephemeral_5m_input_tokens: Option<u64>,
    #[serde(default)]
    pub ephemeral_1h_input_tokens: Option<u64>,
}

/* modelUsage entry: every call in the tree */
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelEntry {
    #[serde(default, deserialize_with = "null_default")]
    pub input_tokens: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    pub cache_creation_input_tokens: Option<u64>,
    #[serde(rename = "costUSD", default)]
    pub cost_usd: Option<f64>,
    #[serde(default)]
    pub context_window: Option<u64>,
    #[serde(default)]
    pub canonical_model: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct SubagentStats {
    #[serde(default, deserialize_with = "null_default")]
    pub spawned: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub completed: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub failed: u64,
    #[serde(default, deserialize_with = "null_default")]
    pub killed: BTreeMap<String, u64>,
}

pub type ModelMap = BTreeMap<String, ModelEntry>;

/* spawned: the main loop called Agent this turn */
pub fn turn_usage(result: &ResultFrame, spawned: bool) -> Usage {
    let main = main_loop(&result.usage);
    let children_done = !spawned || result.subagent_stats.as_ref().is_some_and(all_finished);
    let completeness = if children_done {
        UsageCompleteness::Complete
    } else {
        UsageCompleteness::ChildrenUnknown
    };

    let Some(totals) = &result.model_usage else {
        return Usage {
            scope: UsageScope::SelfOnly,
            completeness,
            run: Some(main),
            session: None,
            models: Vec::new(),
        };
    };

    let since = result.model_usage_since_last_result.as_ref();
    let models = per_model(totals, since);
    let run = since.map(|since| with_split(sum(since), &main));

    Usage {
        scope: UsageScope::Tree,
        completeness,
        run,
        session: Some(sum(totals)),
        models,
    }
}

fn all_finished(stats: &SubagentStats) -> bool {
    stats.completed + stats.failed + stats.killed.values().sum::<u64>() >= stats.spawned
}

fn main_loop(body: &UsageBody) -> TokenCounts {
    let split = body.cache_creation.as_ref();

    TokenCounts {
        uncached_input_tokens: body.input_tokens,
        cache_read_tokens: body.cache_read_input_tokens,
        cache_write_tokens: body.cache_creation_input_tokens,
        cache_write_5m_tokens: split.and_then(|split| split.ephemeral_5m_input_tokens),
        cache_write_1h_tokens: split.and_then(|split| split.ephemeral_1h_input_tokens),
        output_tokens: body.output_tokens,
        reported_cost_usd: None,
    }
}

/* the split is the main loop's; exact only when all writes were its */
fn with_split(run: TokenCounts, main: &TokenCounts) -> TokenCounts {
    if run.cache_write_tokens != main.cache_write_tokens {
        return run;
    }

    TokenCounts {
        cache_write_5m_tokens: main.cache_write_5m_tokens,
        cache_write_1h_tokens: main.cache_write_1h_tokens,
        ..run
    }
}

fn counts(entry: &ModelEntry) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: entry.input_tokens,
        cache_read_tokens: entry.cache_read_input_tokens,
        cache_write_tokens: entry.cache_creation_input_tokens,
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: entry.output_tokens,
        reported_cost_usd: entry.cost_usd,
    }
}

/* an empty map counted nothing */
fn sum(models: &ModelMap) -> TokenCounts {
    models
        .values()
        .map(counts)
        .reduce(|total, more| total.plus(&more))
        .unwrap_or_else(nothing)
}

fn nothing() -> TokenCounts {
    TokenCounts {
        cache_read_tokens: Some(0),
        cache_write_tokens: Some(0),
        reported_cost_usd: Some(0.0),
        ..TokenCounts::default()
    }
}

/* a model missing from since counted nothing */
fn per_model(totals: &ModelMap, since: Option<&ModelMap>) -> Vec<ModelUsage> {
    let names: BTreeSet<&String> = totals
        .keys()
        .chain(since.into_iter().flat_map(|s| s.keys()))
        .collect();

    names
        .into_iter()
        .map(|name| ModelUsage {
            model: name.clone(),
            run: since.map(|since| since.get(name).map_or_else(nothing, counts)),
            session: totals.get(name).map(counts),
        })
        .collect()
}

#[cfg(test)]
#[path = "usage-tests.rs"]
mod tests;
