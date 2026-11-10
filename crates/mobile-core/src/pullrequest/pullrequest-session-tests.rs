use markhor_contract::ids::ProjectId;

use super::*;
use crate::wire::wire_request::Method;
use crate::wire::wire_result::Failure;
use crate::wire::wire_stub::{Stub, ok};

#[tokio::test]
async fn the_list_is_one_get_of_the_projects_prs_route() {
    let stub = Stub::new(|_, _| ok("{}"));
    let seen = Arc::clone(&stub.seen);
    let transport = Transport::Stub(stub);
    let id = ProjectId::new_v7();

    let _ = pull_requests(&transport, id, None).await;

    let sent = seen.lock().unwrap();

    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::Get);
    assert_eq!(sent[0].path, format!("/v1/projects/{id}/prs"));
}

#[tokio::test]
async fn the_next_page_sends_the_servers_cursor() {
    let stub = Stub::new(|_, _| ok("{}"));
    let seen = Arc::clone(&stub.seen);
    let transport = Transport::Stub(stub);
    let id = ProjectId::new_v7();

    let _ = pull_requests(&transport, id, Some("30".to_owned())).await;

    assert_eq!(
        seen.lock().unwrap()[0].path,
        format!("/v1/projects/{id}/prs?cursor=30")
    );
}

#[tokio::test]
async fn a_malformed_reply_is_a_failure_not_an_empty_list() {
    let transport = Transport::Stub(Stub::new(|_, _| ok("{}")));
    let result = pull_requests(&transport, ProjectId::new_v7(), None).await;

    assert!(matches!(result, Err(Failure::Unknown { .. })));
}

#[test]
fn a_bad_project_id_is_refused_before_any_call() {
    assert!(matches!(project_id("nope"), Err(CoreError::Invalid { .. })));
}
