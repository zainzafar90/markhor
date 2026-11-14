#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::server::TestServer;

#[tokio::test]
async fn a_missing_asset_is_404_not_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    let web = tempfile::tempdir().unwrap();

    std::fs::write(web.path().join("index.html"), "<title>markhor</title>").unwrap();
    std::fs::create_dir(web.path().join("assets")).unwrap();
    std::fs::write(web.path().join("assets/app-1.js"), "console.log(1)").unwrap();
    std::fs::write(web.path().join("assets/app-1.js.br"), "brotli").unwrap();

    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![],
        Some(web.path()),
    );
    let client = server.anonymous();
    let missing = client.get("/assets/app-2.js").await;
    let brotli = client
        .send(
            "GET",
            "/assets/app-1.js",
            &[("Accept-Encoding", "br")],
            None,
        )
        .await;

    assert_eq!(missing.status, 404);
    assert!(!missing.body.contains("<title>markhor</title>"));
    assert_eq!(client.get("/assets/app-1.js").await.body, "console.log(1)");
    assert_eq!(brotli.body, "brotli");
    assert!(
        client
            .get("/chats/1")
            .await
            .body
            .contains("<title>markhor</title>")
    );
}

#[tokio::test]
async fn the_app_shell_cannot_be_framed() {
    let dir = tempfile::tempdir().unwrap();
    let web = tempfile::tempdir().unwrap();

    std::fs::write(web.path().join("index.html"), "<title>markhor</title>").unwrap();

    let server = TestServer::start_with(
        dir.path(),
        FakeAdapter::new(Barriers::new()),
        vec![],
        Some(web.path()),
    );
    let shell = server.anonymous().get("/").await;

    assert_eq!(shell.header("x-frame-options"), Some("DENY"));
    assert_eq!(
        shell.header("content-security-policy"),
        Some("frame-ancestors 'none'")
    );
}
