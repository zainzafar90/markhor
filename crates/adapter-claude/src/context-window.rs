use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{Compaction, ContextFill};
use serde::Deserialize;

use crate::usage::{ModelMap, UsageBody};
use crate::wire::{ResultFrame, SystemFrame};

/* compact_boundary metadata; post_tokens is newer */
#[derive(Debug, Default, Deserialize)]
pub struct CompactMetadata {
    #[serde(default)]
    pub pre_tokens: Option<u64>,
    #[serde(default)]
    pub post_tokens: Option<u64>,
}

/* the main loop's model and its last call */
#[derive(Debug, Default)]
pub struct ContextTrack {
    model: String,
    last_fill: Option<u64>,
}

impl ContextTrack {
    pub fn started(&mut self, model: &str) {
        self.model = model.to_owned();
    }

    /* a call's whole prompt plus its reply */
    pub fn called(&mut self, usage: Option<&UsageBody>) {
        let Some(usage) = usage else {
            return;
        };

        self.last_fill = Some(
            usage.input_tokens
                + usage.cache_read_input_tokens.unwrap_or(0)
                + usage.cache_creation_input_tokens.unwrap_or(0)
                + usage.output_tokens,
        );
    }

    /* an older fill no longer describes the context */
    pub fn compacted(&mut self, system: &SystemFrame) -> Vec<AdapterEvent> {
        let metadata = system.compact_metadata.as_ref();

        self.last_fill = None;

        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: metadata.and_then(|found| found.pre_tokens),
            after_tokens: metadata.and_then(|found| found.post_tokens),
        })]
    }

    pub fn finish(&self, result: &ResultFrame) -> Option<AdapterEvent> {
        let used_tokens = self.last_fill?;
        let window_tokens = result
            .model_usage
            .as_ref()
            .and_then(|models| window(models, &self.model));

        Some(AdapterEvent::Context(ContextFill {
            used_tokens,
            window_tokens,
        }))
    }
}

/* the main model's entry, else the only one */
fn window(models: &ModelMap, model: &str) -> Option<u64> {
    let named = models.get(model).or_else(|| {
        models
            .values()
            .find(|entry| entry.canonical_model.as_deref() == Some(model))
    });
    let entry = match named {
        Some(entry) => entry,
        None if models.len() == 1 => models.values().next()?,
        None => return None,
    };

    entry.context_window.filter(|window| *window > 0)
}

#[cfg(test)]
#[path = "context-window-tests.rs"]
mod tests;
