#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::page_guard::{assert_content, assert_wrapper};
use support::pages::{fetch, page_rig, page_url};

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

    let framed = format!("{url}/content");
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
