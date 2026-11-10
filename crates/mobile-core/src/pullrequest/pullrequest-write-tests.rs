use markhor_contract::git_status::PrState;
use markhor_contract::ids::EnvironmentId;
use markhor_contract::pull_request_detail::{PrDetail, PrHeader};
use markhor_contract::pull_request_facts::{Mergeable, PrFailure, PrFailureClass, PrSection};

use super::*;
use crate::wire::wire_request::Method;
use crate::wire::wire_stub::{Stub, ok};

fn failed<T>() -> PrSection<T> {
    PrSection::Failed(PrFailure {
        class: PrFailureClass::GhTimeout,
        reset_at: None,
    })
}

fn detail_json(head: &str) -> String {
    let header = PrHeader {
        repo: "a/b".to_owned(),
        number: 7,
        url: String::new(),
        title: "Fix".to_owned(),
        body: String::new(),
        body_cut: false,
        author: "zain".to_owned(),
        state: PrState::Open,
        head_branch: "fix".to_owned(),
        base_branch: "main".to_owned(),
        head_sha: head.to_owned(),
        review: None,
        mergeable: Mergeable::Clean,
        auto_merge: false,
        labels: Vec::new(),
        reviewers: Vec::new(),
        review_teams: Vec::new(),
        additions: None,
        deletions: None,
        changed_files: None,
        updated_at: String::new(),
        reason: None,
    };
    let detail = PrDetail {
        environment_id: EnvironmentId::new_v7(),
        header,
        checks: failed(),
        conversation: failed(),
        files: failed(),
    };

    serde_json::to_string(&detail).unwrap()
}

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

#[tokio::test]
async fn a_write_reads_the_head_then_posts_it_pinned() {
    let stub = Stub::new(|request, _| match request.method {
        Method::Get => ok(&detail_json("abc")),
        _ => ok(&reply_json()),
    });
    let seen = Arc::clone(&stub.seen);
    let transport = Transport::Stub(stub);
    let id = ProjectId::new_v7();
    let write = PrWrite::Comment {
        body: "hi".to_owned(),
    };

    send(&transport, id, 7, write).await.unwrap();

    let sent = seen.lock().unwrap();

    assert_eq!(sent[1].method, Method::Post);
    assert_eq!(sent[1].path, format!("/v1/projects/{id}/prs/write"));

    let body: serde_json::Value = serde_json::from_str(sent[1].body.as_ref().unwrap()).unwrap();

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
