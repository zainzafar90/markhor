#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use markhor_contract::share::{PREVIEW_TURNS, ShareBody};
use serde_json::json;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{create_conversation, page};
use support::seed::seed_history;
use support::server::TestServer;
use support::share::{markdown, request, share, share_raw};

#[tokio::test]
async fn a_range_from_one_turn_to_another_keeps_only_those_whole_turns() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let wanted = block_id(commands[1]);
    let ordinal = page(&client, chat)
        .await
        .blocks
        .iter()
        .find(|block| block.block_id.0 == wanted)
        .unwrap()
        .ordinal;
    let mut body = request("markdown");

    body["from_ordinal"] = json!(ordinal);
    body["to_ordinal"] = json!(ordinal);

    let export = share(&client, chat, &body).await;
    let text = markdown(&export);

    assert!(text.contains("> prompt 1"), "{text}");
    /* the title is the first prompt */
    assert!(
        !text.contains("> prompt 0") && !text.contains("prompt 2"),
        "{text}"
    );
    assert_eq!(export.turns, 1);
}

#[tokio::test]
async fn the_same_chat_and_options_give_byte_identical_exports() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 2).await;

    for format in ["markdown", "html"] {
        let first = share(&client, chat, &request(format)).await;
        let second = share(&client, chat, &request(format)).await;

        assert_eq!(first, second, "{format}");
    }
}

#[tokio::test]
async fn html_comes_as_items_for_the_page_to_render_and_times_follow_the_readers_zone() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 1).await;
    let utc = share(&client, chat, &request("markdown")).await;
    let mut zoned = request("markdown");

    zoned["utc_offset_minutes"] = json!(-300);

    let west = share(&client, chat, &zoned).await;
    let html = share(&client, chat, &request("html")).await;

    assert!(matches!(html.body, ShareBody::Items { .. }));
    assert_eq!(html.bytes, utc.bytes);
    assert_ne!(markdown(&utc), markdown(&west));
}

#[tokio::test]
async fn the_preview_of_a_long_chat_shows_the_first_turns_and_reports_the_whole() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    seed_history(&dir.path().join("markhor.sqlite3"), chat);

    let mut body = request("markdown");

    body["preview"] = json!(true);

    let preview = share(&client, chat, &body).await;
    let full = share(&client, chat, &request("markdown")).await;

    assert_eq!(preview.shown_turns, PREVIEW_TURNS as u64);
    assert_eq!(preview.turns, 25_000);
    assert_eq!(full.shown_turns, 25_000);
    assert_eq!(preview.bytes, full.bytes);
    assert!(markdown(&preview).len() < markdown(&full).len() / 50);
    assert_eq!(markdown(&full).len() as u64, full.bytes);
}

#[tokio::test]
async fn bad_requests_are_refused_and_unknown_chats_are_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await.to_string();
    let unknown = ConversationId(uuid::Uuid::now_v7()).to_string();
    let mut backwards = request("markdown");
    let mut zone = request("markdown");
    let mut orphan_output = request("markdown");
    let mut unknown_field = request("markdown");

    backwards["from_ordinal"] = json!(9);
    backwards["to_ordinal"] = json!(3);
    zone["utc_offset_minutes"] = json!(9999);
    orphan_output["include"]["tools"] = json!(false);
    orphan_output["include"]["tool_output"] = json!(true);
    unknown_field["redact"] = json!(false);

    for body in [backwards, zone, orphan_output, unknown_field] {
        assert_eq!(share_raw(&client, &chat, &body).await.status, 400, "{body}");
    }

    assert_eq!(
        share_raw(&client, "nope", &request("html")).await.status,
        400
    );
    assert_eq!(
        share_raw(&client, &unknown, &request("html")).await.status,
        404
    );
    assert_eq!(
        server
            .anonymous()
            .get(&format!("/v1/conversations/{chat}/share?format=html"))
            .await
            .status,
        401
    );
}

#[tokio::test]
async fn exports_are_reads_so_they_never_spend_the_write_limit() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await.to_string();

    for round in 0..130 {
        let reply = share_raw(&client, &chat, &request("markdown")).await;

        assert_eq!(reply.status, 200, "round {round}: {}", reply.body);
    }
}
