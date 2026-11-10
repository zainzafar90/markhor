use markhor_contract::ids::EnvironmentId;

use super::*;
use crate::wire::wire_request::Method;
use crate::wire::wire_stub::{Stub, ok};

fn reply_json() -> String {
    let reply = PrWriteReply {
        environment_id: EnvironmentId::new_v7(),
        number: 7,
        head: "abc".to_owned(),
        changed: Vec::new(),
    };

    serde_json::to_string(&reply).unwrap()
}

#[test]
fn comment_text_is_trimmed_and_empty_is_refused() {
    assert_eq!(comment_body("  hi \n").unwrap(), "hi");
    assert!(matches!(
        comment_body(" \n "),
        Err(CoreError::Invalid { .. })
    ));
}

#[test]
fn comment_text_is_capped_in_characters() {
    assert!(comment_body(&"é".repeat(COMMENT_CAP)).is_ok());
    assert!(comment_body(&"é".repeat(COMMENT_CAP + 1)).is_err());
    assert!(comment_body("a\0b").is_err());
}

#[test]
fn head_must_be_short_hex() {
    assert_eq!(head_sha("abc123").unwrap(), "abc123");
    assert!(head_sha(&"a".repeat(64)).is_ok());
    assert!(head_sha("").is_err());
    assert!(head_sha("xyz").is_err());
    assert!(head_sha(&"a".repeat(65)).is_err());
}

#[tokio::test]
async fn a_write_posts_the_given_head_pinned() {
    let stub = Stub::new(|_, _| ok(&reply_json()));
    let seen = Arc::clone(&stub.seen);
    let transport = Transport::Stub(stub);
    let id = ProjectId::new_v7();
    let write = PrWrite::Comment {
        body: "hi".to_owned(),
    };

    send(&transport, id, 7, "abc".to_owned(), write)
        .await
        .unwrap();

    let sent = seen.lock().unwrap();

    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::Post);
    assert_eq!(sent[0].path, format!("/v1/projects/{id}/prs/write"));

    let body: serde_json::Value = serde_json::from_str(sent[0].body.as_ref().unwrap()).unwrap();

    assert_eq!(body["head"], "abc");
    assert_eq!(body["number"], 7);
    assert_eq!(body["write"]["kind"], "comment");
}

#[test]
fn approval_is_a_review_with_no_text() {
    let json = serde_json::to_value(approval()).unwrap();

    assert_eq!(json["kind"], "review");
    assert_eq!(json["verdict"], "approve");
    assert_eq!(json["comments"].as_array().unwrap().len(), 0);
}
