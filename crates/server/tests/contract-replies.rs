#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::harness::Harness;
use markhor_contract::reply::{AcceptedReply, EnvironmentInfo, ErrorReply};
use markhor_contract::write::{ConversationCreatedReply, OkReply};
use serde_json::json;

use support::fixture::{copy_from, fixture, sorted_keys};
use support::server::TestServer;

const VOLATILE_RECEIPT: &[&str] = &[
    "/environment_id",
    "/receipt/accepted_at",
    "/receipt/settings_snapshot/cwd",
];

#[tokio::test]
async fn accepted_replayed_and_conflict_replies_match_golden_fixtures() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().hang());

    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, adapter)]);
    let client = server.client();
    let environment: EnvironmentInfo = client.get("/v1/environment").await.json();
    let mut create = fixture("conversation-create");

    create["cwd"] = json!(cwd.path().to_str().unwrap());

    let created = client.post("/v1/conversations", &create).await;
    let mut created_value = created.value();

    assert_eq!(created.status, 201, "{}", created.body);
    created.json::<ConversationCreatedReply>();
    copy_from(
        &mut created_value,
        &fixture("conversation-created-reply"),
        &["/environment_id", "/cwd"],
    );
    assert_eq!(created_value, fixture("conversation-created-reply"));

    let mut submit = fixture("command-submit-queue-next");

    submit["expected_environment_id"] = json!(environment.environment_id);

    let path = "/v1/conversations/01920000-0000-7000-8000-00000000c001/commands";
    let accepted = client.post(path, &submit).await;
    let mut accepted_value = accepted.value();

    assert_eq!(accepted.status, 201, "{}", accepted.body);
    accepted.json::<AcceptedReply>();
    copy_from(
        &mut accepted_value,
        &fixture("reply-accepted"),
        VOLATILE_RECEIPT,
    );
    assert_eq!(accepted_value, fixture("reply-accepted"));

    let replayed = client.post(path, &submit).await;
    let mut replayed_value = replayed.value();

    assert_eq!(replayed.status, 200);
    replayed.json::<AcceptedReply>();
    copy_from(
        &mut replayed_value,
        &fixture("reply-replayed"),
        VOLATILE_RECEIPT,
    );
    copy_from(
        &mut replayed_value,
        &fixture("reply-replayed"),
        &["/status"],
    );
    assert_eq!(replayed_value, fixture("reply-replayed"));

    submit["text"] = json!("Say hi in two words.");

    let conflict = client.post(path, &submit).await;
    let mut conflict_value = conflict.value();

    assert_eq!(conflict.status, 409);
    conflict.json::<ErrorReply>();
    copy_from(
        &mut conflict_value,
        &fixture("reply-error-command-id-conflict"),
        &["/environment_id"],
    );
    assert_eq!(conflict_value, fixture("reply-error-command-id-conflict"));
}

#[tokio::test]
async fn environment_and_ok_replies_parse_as_contract_types() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir.path(), vec![(Harness::Claude, adapter)]);
    let client = server.client();
    let environment = client.get("/v1/environment").await;
    let keys = sorted_keys;

    assert_eq!(environment.status, 200);
    environment.json::<EnvironmentInfo>();
    assert_eq!(keys(&environment.value()), keys(&fixture("environment")));

    let conversation = support::flow::create_conversation(&client).await;
    let resumed = client
        .post(
            &format!("/v1/conversations/{conversation}/queue/resume"),
            &json!({}),
        )
        .await;

    assert_eq!(resumed.status, 200);
    assert_eq!(keys(&resumed.value()), keys(&fixture("reply-ok")));
    resumed.json::<OkReply>();

    let list = client.get("/v1/conversations").await;
    let mut list_value = list.value();
    let mut expected = fixture("conversation-list");

    /* the fixture's second row shows the attention shape */
    expected["conversations"] = json!([expected["conversations"][0].clone()]);

    copy_from(
        &mut list_value,
        &expected,
        &[
            "/environment_id",
            "/conversations/0/conversation_id",
            "/conversations/0/last_activity_at",
        ],
    );
    list_value["conversations"][0]["status"] = json!("running");
    assert_eq!(list_value, expected);
}
