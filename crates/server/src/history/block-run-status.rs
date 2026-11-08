use markhor_contract::block::BlockKind;
use markhor_contract::event::RunEndStatus;
use markhor_contract::run_end::EndReason;

use crate::account::store::stored_account;
use crate::history::block_row::required;
use crate::op_error::OpError;

pub struct StoredRunEnd {
    pub status: Option<String>,
    pub error: Option<String>,
    pub reason: Option<String>,
    /* the run's own account, from its dispatch */
    pub account: Option<String>,
    /* journal times of run.started and run.ended */
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
}

pub fn run_status_kind(stored: StoredRunEnd, block_id: &str) -> Result<BlockKind, OpError> {
    Ok(BlockKind::RunStatus {
        status: parse_stored::<RunEndStatus>(&required(stored.status, block_id)?)?,
        error: stored.error,
        reason: stored
            .reason
            .as_deref()
            .map(parse_stored::<EndReason>)
            .transpose()?,
        account: stored_account(stored.account)?,
        started_at: stored.started_at,
        ended_at: stored.ended_at,
    })
}

fn parse_stored<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored run value {text}")))
}
