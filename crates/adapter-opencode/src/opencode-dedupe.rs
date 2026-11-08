use markhor_contract::adapter::AdapterEvent;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};

use crate::bus::Kind;
use crate::normalize::Normalizer;
use crate::payload::Tokens;

impl Normalizer {
    pub(crate) fn delta(
        &mut self,
        message: String,
        kind: Kind,
        text: &str,
    ) -> Option<AdapterEvent> {
        if text.is_empty() {
            return None;
        }

        *self.sent_text.entry((message, kind)).or_default() += text.len();

        Some(match kind {
            Kind::Text => AdapterEvent::TextDelta(text.to_owned()),
            Kind::Reasoning => AdapterEvent::ReasoningDelta(text.to_owned()),
        })
    }

    /* emits only what live deltas did not */
    pub(crate) fn catch_up(
        &mut self,
        message: &str,
        kind: Kind,
        full: &str,
    ) -> Option<AdapterEvent> {
        let sent = self
            .sent_text
            .get(&(message.to_owned(), kind))
            .copied()
            .unwrap_or(0);

        let missing = full.get(sent..).filter(|missing| !missing.is_empty())?;

        self.delta(message.to_owned(), kind, missing)
    }

    pub(crate) fn call(
        &mut self,
        tool: String,
        name: Option<String>,
        input: String,
    ) -> Option<AdapterEvent> {
        if !self.calls.insert(tool.clone()) {
            return None;
        }

        let name = name
            .or_else(|| self.names.get(&tool).cloned())
            .unwrap_or_else(|| "tool".to_owned());

        Some(AdapterEvent::ToolCall {
            tool_id: tool,
            name,
            input,
        })
    }

    pub(crate) fn result(
        &mut self,
        tool: String,
        is_error: bool,
        output: String,
    ) -> Option<AdapterEvent> {
        if !self.results.insert(tool.clone()) {
            return None;
        }

        Some(AdapterEvent::ToolResult {
            tool_id: tool,
            is_error,
            output,
        })
    }

    /* pauses the silence watchdog */
    pub fn tool_running(&self) -> bool {
        self.calls.difference(&self.results).next().is_some()
    }

    /* steps and side calls, each counted once */
    pub fn total_usage(&self) -> Option<Usage> {
        let run = self
            .usage
            .values()
            .map(token_counts)
            .reduce(|total, more| total.plus(&more))?;
        let completeness = if self.children.is_empty() {
            UsageCompleteness::Complete
        } else {
            UsageCompleteness::ChildrenUnknown
        };

        Some(Usage {
            scope: UsageScope::SelfOnly,
            completeness,
            run: Some(run),
            session: self.session_total.as_ref().map(token_counts),
            models: Vec::new(),
        })
    }
}

/* input excludes cache; reasoning is billed output */
fn token_counts(tokens: &Tokens) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: tokens.input,
        cache_read_tokens: tokens.cache.map(|cache| cache.0),
        cache_write_tokens: tokens.cache.map(|cache| cache.1),
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: tokens.output + tokens.reasoning,
        reported_cost_usd: tokens.cost,
    }
}
