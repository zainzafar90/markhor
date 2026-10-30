use std::time::Duration;

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* how long a move waits for a folder another run holds */
pub const FOLDER_WAIT: Duration = Duration::from_secs(30);

pub fn refused(why: &str) -> OpError {
    OpError::rejected(ErrorCode::MoveRefused, why)
}
