#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::git::DiffPatch;
use markhor_contract::pull_request_detail::{PrChecks, PrDetail, PrPatchReply};
use markhor_contract::pull_request_facts::{PrFailureClass, PrReason, PrSection};
use serde_json::json;

use support::pull_requests::{HEAD, NEXT_HEAD, PrWorld, diff_text, view_json};

#[tokio::test]
async fn detail_reads_header_checks_conversation_and_files_for_one_head() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = world.get("/12").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let detail: PrDetail = reply.json();

    assert_eq!(detail.header.head_sha, HEAD);
    assert_eq!(detail.header.repo, "zain/site");
    assert_eq!(detail.header.reason, Some(PrReason::ChecksFailing));
    assert!(matches!(&detail.checks, PrSection::Ready(checks) if checks.head_sha == HEAD));
    assert!(matches!(&detail.conversation, PrSection::Ready(talk) if talk.threads.len() == 1));
    assert!(matches!(&detail.files, PrSection::Ready(files) if files.files.len() == 3));
}

#[tokio::test]
async fn a_failed_thread_read_leaves_the_header_checks_and_files_ready() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("fail-threads", "error connecting to api.github.com");

    let detail: PrDetail = world.get("/12").await.json();

    assert!(matches!(
        &detail.conversation,
        PrSection::Failed(failure) if failure.class == PrFailureClass::GhUnreachable
    ));
    assert!(matches!(detail.checks, PrSection::Ready(_)));
    assert!(matches!(detail.files, PrSection::Ready(_)));
}

#[tokio::test]
async fn a_six_hundred_file_pr_lists_five_hundred_and_says_it_cut_one_hundred() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("diff-12.patch", &diff_text(600));
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("\"changedFiles\":3", "\"changedFiles\":600"),
    );

    let detail: PrDetail = world.get("/12?refresh=1").await.json();
    let PrSection::Ready(files) = detail.files else {
        panic!("files failed");
    };

    assert_eq!((files.cut.shown, files.cut.total), (500, 600));
    assert_eq!(files.files.len(), 500);
}

#[tokio::test]
async fn checks_route_returns_the_checks_section_for_the_head() {
    let world = PrWorld::start().await;

    world.seed(12);

    let section: PrSection<PrChecks> = world.get("/12/checks").await.json();
    let PrSection::Ready(checks) = section else {
        panic!("checks failed");
    };

    assert_eq!(checks.head_sha, HEAD);
    assert_eq!(checks.checks[0].name, "test");
    assert_eq!(checks.checks[0].required, Some(true));
}

#[tokio::test]
async fn a_patch_is_served_from_the_hosts_diff_at_the_listed_head() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;

    let reply = world
        .get(&format!("/12/patch?path=src/f1.ts&head={HEAD}"))
        .await;
    let patch: PrPatchReply = reply.json();

    assert!(matches!(patch.patch, DiffPatch::Text { text } if text.starts_with("@@ -1,2 +1,2 @@")));
    assert_eq!(patch.head_sha, HEAD);
    assert_eq!(world.calls_of("pr diff"), 1);
}

#[tokio::test]
async fn a_patch_asked_at_an_old_head_is_pr_head_moved() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;
    world.write("view-12.json", &view_json(12, NEXT_HEAD));
    world.get("/12?refresh=1").await;

    let reply = world
        .get(&format!("/12/patch?path=src/f1.ts&head={HEAD}"))
        .await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("pr_head_moved"));
}

#[tokio::test]
async fn a_file_not_in_the_pr_is_not_found_and_bad_input_is_invalid() {
    let world = PrWorld::start().await;

    world.seed(12);

    let missing = world
        .get(&format!("/12/patch?path=nope.ts&head={HEAD}"))
        .await;
    let bad_head = world.get("/12/patch?path=src/f1.ts&head=abc").await;
    let bad_number = world.get("/0").await;

    assert_eq!(missing.status, 404, "{}", missing.body);
    assert_eq!(bad_head.status, 400, "{}", bad_head.body);
    assert_eq!(bad_number.status, 400, "{}", bad_number.body);
}

#[tokio::test]
async fn checks_read_at_another_head_are_never_shown_beside_the_header() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "graphql-checks.json",
        &support::pull_requests::checks_json(NEXT_HEAD, "FAILURE"),
    );

    let detail: PrDetail = world.get("/12").await.json();

    assert!(matches!(detail.checks, PrSection::Failed(_)));
    assert_eq!(detail.header.head_sha, HEAD);
}
