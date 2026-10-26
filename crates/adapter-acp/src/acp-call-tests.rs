use super::*;

fn rpc(code: i64, message: &str) -> CallError {
    CallError::Rpc(RpcError {
        code,
        message: message.to_owned(),
    })
}

#[test]
fn the_reserved_auth_code_and_the_common_wordings_mean_sign_in() {
    assert!(rpc(AUTH_REQUIRED, "").is_auth_required());
    assert!(rpc(-1, "Authentication required").is_auth_required());
    assert!(rpc(-1, "error: auth_required").is_auth_required());
}

#[test]
fn an_ordinary_failure_or_a_timeout_is_not_a_sign_in_problem() {
    assert!(!rpc(-32603, "internal error").is_auth_required());
    assert!(!CallError::TimedOut.is_auth_required());
    assert!(!CallError::Closed(None).is_auth_required());
}
