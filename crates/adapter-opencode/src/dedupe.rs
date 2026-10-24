use zenro_contract::adapter::AdapterEvent;
use zenro_contract::usage::Usage;

use crate::bus::Kind;
use crate::normalize::Normalizer;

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

    /* steps and side calls, each counted once */
    pub fn total_usage(&self) -> Option<Usage> {
        if self.usage.is_empty() {
            return None;
        }

        let steps = self.usage.values();
        let cached: Vec<(u64, u64)> = steps.clone().filter_map(|tokens| tokens.cache).collect();
        let costs: Vec<f64> = steps.clone().filter_map(|tokens| tokens.cost).collect();
        let cost_known = costs.len() == self.usage.len();

        Some(Usage {
            uncached_input_tokens: steps.clone().map(|tokens| tokens.input).sum(),
            cache_read_tokens: (!cached.is_empty()).then(|| cached.iter().map(|c| c.0).sum()),
            cache_write_tokens: (!cached.is_empty()).then(|| cached.iter().map(|c| c.1).sum()),
            cache_write_5m_tokens: None,
            cache_write_1h_tokens: None,
            output_tokens: steps.map(|tokens| tokens.output + tokens.reasoning).sum(),
            reported_cost_usd: cost_known.then(|| costs.iter().sum()),
        })
    }
}
