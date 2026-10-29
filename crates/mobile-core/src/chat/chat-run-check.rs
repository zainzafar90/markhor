use crate::chat::chat_state::ChatState;
use crate::ffi::ffi_error::CoreError;

pub fn check_run(state: &ChatState, expected: Option<&str>) -> Result<(), CoreError> {
    match expected {
        Some(run) if !state.running || state.run_id.as_deref() != Some(run) => {
            Err(CoreError::RunChanged)
        }
        _ => Ok(()),
    }
}

pub fn require_run(state: &ChatState, expected: Option<&str>) -> Result<(), CoreError> {
    /* steer and Send now always name the run the user saw */
    if expected.is_none() {
        return Err(CoreError::RunChanged);
    }

    check_run(state, expected)
}
