use std::sync::Arc;

use crate::demo::demo_ids::conversation;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_demo_kit::demo;
use crate::wire::wire_request::Method;
use crate::wire::wire_stub::{Stub, gone, ok};
use crate::wire::wire_transport::Transport;

const OPENED: &str = r#"{"link_id":"k3J9-x_Z","url":"/page/k3J9-x_Z","title":"Pulse toy","size":2900,"expires_in_secs":600}"#;
const RENEWED: &str = r#"{"expires_in_secs":600}"#;

fn chat() -> String {
    conversation(1).unwrap().to_string()
}

async fn with(script: Stub) -> Arc<crate::session::session_core::Session> {
    let session = demo().await;

    session.install(Some(Arc::new(Transport::Stub(script))));

    session
}

#[tokio::test]
async fn opening_posts_the_path_and_builds_an_absolute_url() {
    let stub = Stub::new(|_, _| ok(OPENED));
    let seen = Arc::clone(&stub.seen);
    let session = with(stub).await;
    let link = session
        .open_page_link(&chat(), "out/demo.html", None)
        .await
        .unwrap();
    let sent = seen.lock().unwrap();

    assert_eq!(sent[0].method, Method::Post);
    assert_eq!(sent[0].path, format!("/v1/conversations/{}/pages", chat()));
    assert_eq!(sent[0].body.as_deref(), Some(r#"{"path":"out/demo.html"}"#));
    assert_eq!(link.url, "https://demo.markhor.test/page/k3J9-x_Z");
    assert_eq!(link.link_id, "k3J9-x_Z");
    assert_eq!(link.title, "Pulse toy");
    assert_eq!(link.size, 2900);
    assert_eq!(link.expires_in_secs, 600);
}

#[tokio::test]
async fn a_reply_url_for_another_host_is_refused() {
    let hostile = OPENED.replace("/page/k3J9-x_Z", "https://evil.test/page/x");
    let session = with(Stub::new(move |_, _| ok(&hostile))).await;
    let result = session.open_page_link(&chat(), "a.html", None).await;

    assert!(matches!(result, Err(CoreError::Invalid { .. })));
}

#[tokio::test]
async fn a_path_that_leaves_the_folder_never_reaches_the_server() {
    let stub = Stub::new(|_, _| ok(OPENED));
    let seen = Arc::clone(&stub.seen);
    let session = with(stub).await;
    let result = session.open_page_link(&chat(), "../x.html", None).await;

    assert!(matches!(result, Err(CoreError::Invalid { .. })));
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_malformed_open_reply_is_an_error_not_a_default() {
    let session = with(Stub::new(|_, _| ok(r#"{"link_id":"a"}"#))).await;
    let result = session.open_page_link(&chat(), "a.html", None).await;

    assert!(matches!(result, Err(CoreError::Offline { .. })));
}

#[tokio::test]
async fn a_refusal_keeps_its_status() {
    let session = with(Stub::new(|_, _| gone(404))).await;
    let result = session.open_page_link(&chat(), "a.html", None).await;

    assert!(matches!(
        result,
        Err(CoreError::Rejected { .. } | CoreError::Offline { .. })
    ));
}

#[tokio::test]
async fn renewing_posts_to_the_link_and_returns_the_new_lifetime() {
    let stub = Stub::new(|_, _| ok(RENEWED));
    let seen = Arc::clone(&stub.seen);
    let session = with(stub).await;
    let secs = session.renew_page_link("k3J9-x_Z", None).await.unwrap();

    assert_eq!(secs, 600);
    assert_eq!(seen.lock().unwrap()[0].method, Method::Post);
    assert_eq!(seen.lock().unwrap()[0].path, "/v1/pages/k3J9-x_Z/renew");
}

#[tokio::test]
async fn a_link_id_with_path_characters_is_refused_before_any_call() {
    let stub = Stub::new(|_, _| ok(RENEWED));
    let seen = Arc::clone(&stub.seen);
    let session = with(stub).await;

    for bad in ["", "../x", "a/b", "a?b", "a b"] {
        assert!(session.renew_page_link(bad, None).await.is_err(), "{bad}");
    }

    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_demo_server_opens_its_sample_page() {
    let session = demo().await;
    let link = session
        .open_page_link(&chat(), "pages/pulse.html", None)
        .await
        .unwrap();

    assert_eq!(link.url, "https://demo.markhor.test/page/demo-pulse");
    assert_eq!(
        session.renew_page_link(&link.link_id, None).await.unwrap(),
        600
    );
    assert!(
        session
            .open_page_link(&chat(), "x.html", None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_demo_chat_with_a_word_id_still_opens_the_sample() {
    let session = demo().await;
    let link = session
        .open_page_link("show-demo", "pages/pulse.html", None)
        .await
        .unwrap();

    assert_eq!(link.title, "Pulse toy");
}
