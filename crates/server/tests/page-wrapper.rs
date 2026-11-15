#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::page_guard::{assert_content, assert_wrapper};
use support::pages::{PAGE, content, fetch, framed_path, page_rig, page_url};
use support::recovery::database;

#[tokio::test]
async fn the_agent_bytes_never_load_as_a_top_level_document() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;

    for dest in ["document", "object", "embed"] {
        for path in [
            format!("{url}/content"),
            "/page/0123456789abcdef0123456789abcdef/content".to_owned(),
        ] {
            let reply = rig
                .anonymous
                .send("GET", &path, &[("Sec-Fetch-Dest", dest)], None)
                .await;

            assert_eq!(
                (reply.status, reply.body.as_str()),
                (400, ""),
                "{dest} {path}"
            );
        }
    }

    let top = rig
        .anonymous
        .send("GET", &url, &[("Sec-Fetch-Dest", "document")], None)
        .await;

    assert_eq!(top.status, 200);
    assert_wrapper(&top);
}

#[tokio::test]
async fn only_get_and_head_reach_a_page() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let head = fetch(&rig.anonymous, "HEAD", &url).await;

    let framed = framed_path(&rig.anonymous, &url).await;
    let content_head = fetch(&rig.anonymous, "HEAD", &framed).await;

    assert_eq!((head.status, head.body.as_str()), (200, ""));
    assert_wrapper(&head);
    assert_eq!((content_head.status, content_head.body.as_str()), (200, ""));
    assert_content(&content_head);

    for method in ["POST", "PUT", "DELETE", "PATCH", "OPTIONS"] {
        for path in [&url, &framed] {
            assert_eq!(
                fetch(&rig.anonymous, method, path).await.status,
                405,
                "{method} {path}"
            );
        }
    }
}

#[tokio::test]
async fn content_needs_a_fresh_ticket_from_its_own_wrapper() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let other = page_url(&rig, "bare.htm").await;
    let iframe = [("Sec-Fetch-Dest", "iframe")];
    let bare = format!("{url}/content");

    for headers in [&[][..], &iframe[..]] {
        let reply = rig.anonymous.send("GET", &bare, headers, None).await;

        assert_eq!(
            (reply.status, reply.body.as_str()),
            (400, ""),
            "{headers:?}"
        );
    }

    let made_up = format!("{bare}?t=0123456789abcdef0123456789abcdef");
    let foreign = framed_path(&rig.anonymous, &other)
        .await
        .replace(&other, &url);
    let still = framed_path(&rig.anonymous, &format!("{url}?still=1"))
        .await
        .replace("still=1&", "");

    for path in [made_up, foreign, still] {
        let reply = rig.anonymous.send("GET", &path, &iframe, None).await;

        assert_eq!((reply.status, reply.body.as_str()), (404, ""), "{path}");
    }

    let framed = framed_path(&rig.anonymous, &url).await;
    let first = rig.anonymous.send("GET", &framed, &[], None).await;
    let again = rig.anonymous.send("GET", &framed, &iframe, None).await;

    assert_eq!((first.status, first.body.as_str()), (200, PAGE));
    assert_content(&first);
    assert_eq!((again.status, again.body.as_str()), (404, ""));

    let ticketed_wrapper = fetch(&rig.anonymous, "GET", &format!("{url}?t=00")).await;

    assert_eq!(ticketed_wrapper.status, 400);
}

#[tokio::test]
async fn a_link_ends_when_its_chat_settles_in_another_folder() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let renew = format!("/v1/pages/{}/renew", url.trim_start_matches("/page/"));
    let elsewhere = rig.repo.with_file_name("elsewhere");

    assert_eq!(content(&rig.anonymous, &url).await.status, 200);
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("index.html"), PAGE).unwrap();
    database(&rig.server.data_dir)
        .execute(
            "UPDATE conversations SET cwd = ?1 WHERE conversation_id = ?2",
            (elsewhere.to_string_lossy(), rig.chat.to_string()),
        )
        .unwrap();

    let moved = content(&rig.anonymous, &url).await;

    assert_eq!((moved.status, moved.body.as_str()), (404, ""));
    assert_eq!(rig.client.post(&renew, &json!({})).await.status, 404);
}
