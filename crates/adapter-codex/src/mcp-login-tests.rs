use serde_json::json;

use super::{authorization_url, checked_name};

#[test]
fn the_login_reply_must_carry_a_url() {
    let reply =
        json!({ "authorizationUrl": "https://auth.example/authorize?x=1", "loginId": "l1" });

    assert_eq!(
        authorization_url(&reply),
        Ok("https://auth.example/authorize?x=1".to_owned())
    );
    assert!(authorization_url(&json!({ "loginId": "l1" })).is_err());
    assert!(authorization_url(&json!({ "authorizationUrl": "" })).is_err());
}

#[test]
fn server_names_are_bounded_and_printable() {
    assert!(checked_name("linear").is_ok());
    assert!(checked_name("").is_err());
    assert!(checked_name("a\nb").is_err());
    assert!(checked_name(&"x".repeat(201)).is_err());
}
