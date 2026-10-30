use super::*;

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        body: body.to_owned(),
        retry_after_ms: None,
    }
}

const REJECTION: &str = r#"{"environment_id":null,"error":"approval_resolved","message":"gone"}"#;

#[test]
fn a_2xx_body_decodes() {
    let ok: ApiResult<serde_json::Value> = decode_reply(&reply(200, r#"{"a":1}"#));

    assert_eq!(ok.unwrap()["a"], 1);
}

#[test]
fn a_2xx_with_a_bad_body_is_unknown_and_names_no_content() {
    let bad: ApiResult<markhor_contract::write::OkReply> = decode_reply(&reply(200, "secret-text"));
    let Err(Failure::Unknown { reason }) = bad else {
        panic!("expected unknown");
    };

    assert!(reason.starts_with("HTTP 200 with invalid body"));
    assert!(!reason.contains("secret-text"));
}

#[test]
fn a_contract_error_is_a_rejection_with_its_retry_after() {
    let mut input = reply(409, REJECTION);

    input.retry_after_ms = Some(3_000);

    let result: ApiResult<serde_json::Value> = decode_reply(&input);
    let Err(Failure::Rejected {
        status,
        error,
        retry_after_ms,
    }) = result
    else {
        panic!("expected a rejection");
    };

    assert_eq!(status, 409);
    assert_eq!(error.error, ErrorCode::ApprovalResolved);
    assert_eq!(retry_after_ms, Some(3_000));
}

#[test]
fn an_error_status_without_a_contract_body_is_unknown() {
    let result: ApiResult<serde_json::Value> =
        decode_reply(&reply(502, "<html>bad gateway</html>"));

    assert_eq!(
        result.unwrap_err(),
        Failure::unknown("HTTP 502 without a contract error body")
    );
}

#[test]
fn a_401_is_unauthorized_whatever_its_body_is() {
    let huge = "x".repeat(2_000_000);
    let contract = r#"{"environment_id":null,"error":"unauthorized","message":"no"}"#;

    for body in ["", "{", "<html>", contract, huge.as_str()] {
        let denied: ApiResult<serde_json::Value> = decode_reply(&reply(401, body));

        assert_eq!(denied.unwrap_err(), Failure::Unauthorized);
    }

    assert!(!Failure::unknown("x").is_unauthorized());
}

#[test]
fn a_401_reaches_native_as_unpaired_and_logs_only_a_class() {
    assert!(matches!(
        into_core(Failure::Unauthorized),
        CoreError::Unpaired
    ));
    assert_eq!(Failure::Unauthorized.class(), "unauthorized");
    assert_eq!(Failure::unknown("secret-text").class(), "unknown");
}

#[test]
fn a_rejection_reaches_native_with_its_code_and_hidden_secrets() {
    let failure = Failure::Rejected {
        status: 409,
        error: ErrorReply {
            environment_id: None,
            error: ErrorCode::ApprovalResolved,
            message: "see https://a.test/x?token=abc123".into(),
            detail: None,
            reset_at: None,
        },
        retry_after_ms: None,
    };
    let CoreError::Rejected { code, message, .. } = into_core(failure) else {
        panic!("expected rejected");
    };

    assert_eq!(code, "approval_resolved");
    assert!(!message.contains("abc123"));
}
