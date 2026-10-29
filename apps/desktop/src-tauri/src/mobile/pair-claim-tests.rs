use super::*;

fn response(status: u16, body: &str) -> Response {
    tauri::http::Response::builder()
        .status(status)
        .header("Location", "http://unsafe.test/leak")
        .body(body.to_owned())
        .unwrap()
        .into()
}

const PAIRED: &str = r#"{"environment_id":"00000000-0000-4000-8000-000000000001","device_id":"phone","token":"claimed"}"#;

#[tokio::test]
async fn valid_claim_reply_yields_the_token() {
    assert_eq!(
        read_claim_response(response(200, PAIRED)).await.unwrap(),
        "claimed"
    );
}

#[tokio::test]
async fn rejected_and_redirected_pairing_responses_are_errors() {
    for status in [301, 302, 307, 308, 401, 403, 500] {
        assert!(checked_response(Ok(response(status, ""))).await.is_err());
    }
}

#[tokio::test]
async fn malformed_and_empty_tokens_are_refused() {
    for body in [
        "{}".to_owned(),
        "not json".to_owned(),
        PAIRED.replace("claimed", " "),
    ] {
        assert!(read_claim_response(response(200, &body)).await.is_err());
    }
}

#[tokio::test]
async fn oversized_claim_reply_is_refused() {
    let result = read_claim_response(response(200, &"x".repeat(65_537))).await;

    assert!(result.err().unwrap().contains("too large"));
}

#[test]
fn server_navigation_never_contains_credentials() {
    let url = crate::mobile::window::server_url("https://server.test").unwrap();

    assert!(url.fragment().is_none());
    assert!(url.query().is_none());
}
