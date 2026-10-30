use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

pub fn checkpoint_unavailable(message: &str) -> OpError {
    OpError::rejected(ErrorCode::CheckpointUnavailable, message)
}
