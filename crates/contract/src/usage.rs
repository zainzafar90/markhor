use serde::{Deserialize, Serialize};

/* null: the agent did not report it */
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub uncached_input_tokens: u64,
    pub cache_read_tokens: Option<u64>,
    pub cache_write_tokens: Option<u64>,
    /* null when the agent does not split writes */
    pub cache_write_5m_tokens: Option<u64>,
    pub cache_write_1h_tokens: Option<u64>,
    /* billed output, reasoning included */
    pub output_tokens: u64,
    pub reported_cost_usd: Option<f64>,
}
