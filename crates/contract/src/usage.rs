use serde::{Deserialize, Serialize};

/* null: the agent did not report it */
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct TokenCounts {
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

/* self_only: the agent's own calls, no children */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageScope {
    SelfOnly,
    Tree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageCompleteness {
    Complete,
    ChildrenUnknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelUsage {
    pub model: String,
    pub run: Option<TokenCounts>,
    pub session: Option<TokenCounts>,
}

/* sum run, never session: session is cumulative */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub scope: UsageScope,
    pub completeness: UsageCompleteness,
    /* this run alone; null: not derivable */
    pub run: Option<TokenCounts>,
    /* the agent's running total for the session */
    pub session: Option<TokenCounts>,
    pub models: Vec<ModelUsage>,
}

impl TokenCounts {
    /* None when any count went backwards */
    pub fn since(&self, earlier: &TokenCounts) -> Option<TokenCounts> {
        Some(TokenCounts {
            uncached_input_tokens: self
                .uncached_input_tokens
                .checked_sub(earlier.uncached_input_tokens)?,
            cache_read_tokens: minus(self.cache_read_tokens, earlier.cache_read_tokens)?,
            cache_write_tokens: minus(self.cache_write_tokens, earlier.cache_write_tokens)?,
            cache_write_5m_tokens: minus(
                self.cache_write_5m_tokens,
                earlier.cache_write_5m_tokens,
            )?,
            cache_write_1h_tokens: minus(
                self.cache_write_1h_tokens,
                earlier.cache_write_1h_tokens,
            )?,
            output_tokens: self.output_tokens.checked_sub(earlier.output_tokens)?,
            reported_cost_usd: cost_minus(self.reported_cost_usd, earlier.reported_cost_usd)?,
        })
    }

    /* unknown plus known stays unknown */
    pub fn plus(&self, other: &TokenCounts) -> TokenCounts {
        let both = |a: Option<u64>, b: Option<u64>| Some(a? + b?);

        TokenCounts {
            uncached_input_tokens: self.uncached_input_tokens + other.uncached_input_tokens,
            cache_read_tokens: both(self.cache_read_tokens, other.cache_read_tokens),
            cache_write_tokens: both(self.cache_write_tokens, other.cache_write_tokens),
            cache_write_5m_tokens: both(self.cache_write_5m_tokens, other.cache_write_5m_tokens),
            cache_write_1h_tokens: both(self.cache_write_1h_tokens, other.cache_write_1h_tokens),
            output_tokens: self.output_tokens + other.output_tokens,
            reported_cost_usd: self
                .reported_cost_usd
                .zip(other.reported_cost_usd)
                .map(|(a, b)| a + b),
        }
    }
}

/* outer None: went backwards; inner None: unknown */
fn minus(later: Option<u64>, earlier: Option<u64>) -> Option<Option<u64>> {
    match (later, earlier) {
        (Some(later), Some(earlier)) => later.checked_sub(earlier).map(Some),
        _ => Some(None),
    }
}

fn cost_minus(later: Option<f64>, earlier: Option<f64>) -> Option<Option<f64>> {
    match (later, earlier) {
        (Some(later), Some(earlier)) if later >= earlier => Some(Some(later - earlier)),
        (Some(_), Some(_)) => None,
        _ => Some(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(input: u64, read: Option<u64>, cost: Option<f64>) -> TokenCounts {
        TokenCounts {
            uncached_input_tokens: input,
            cache_read_tokens: read,
            output_tokens: input / 10,
            reported_cost_usd: cost,
            ..TokenCounts::default()
        }
    }

    #[test]
    fn snapshots_subtract_and_refuse_to_go_backwards() {
        let first = counts(100, Some(50), Some(0.5));
        let second = counts(140, Some(70), Some(0.75));

        assert_eq!(second.since(&first), Some(counts(40, Some(20), Some(0.25))));
        assert_eq!(first.since(&second), None);
        assert_eq!(
            counts(140, None, None).since(&first),
            Some(counts(40, None, None))
        );
    }

    #[test]
    fn sums_keep_unknown_unknown() {
        let known = counts(10, Some(1), Some(0.5));
        let unknown = counts(20, None, None);

        assert_eq!(known.plus(&known), counts(20, Some(2), Some(1.0)));
        assert_eq!(known.plus(&unknown), counts(30, None, None));
    }
}
