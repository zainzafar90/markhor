#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use support::binary::{markhor_cli, spawn_markhor, text};

async fn pair(dir: &Path, host: Option<&str>) -> std::process::Output {
    let mut args = vec!["pair".to_owned(), "--data-dir".to_owned()];

    args.push(dir.to_str().unwrap().to_owned());

    if let Some(host) = host {
        args.extend(["--host".to_owned(), host.to_owned()]);
    }

    markhor_cli(&args).await
}

async fn serve_refused(dir: &Path, bind: &str) -> String {
    let dir = dir.to_str().unwrap();
    let args = [
        "serve",
        "--bind",
        bind,
        "--data-dir",
        dir,
        "--harness",
        "fake",
    ];
    let output = markhor_cli(&args).await;

    assert!(!output.status.success(), "{bind} must be refused");

    text(&output.stderr)
}

#[tokio::test]
async fn pair_prints_a_fresh_one_use_link_without_the_master_token() {
    let dir = tempfile::tempdir().unwrap();
    let server = spawn_markhor(dir.path()).await;
    let token = server.client.token.clone().unwrap();
    let default = pair(dir.path(), None).await;
    let tailnet = pair(dir.path(), Some("box.tail1234.ts.net:7420")).await;
    let default = text(&default.stdout);
    let tailnet = text(&tailnet.stdout);

    assert!(
        default.starts_with("http://127.0.0.1:7420/#pair="),
        "{default}"
    );
    assert!(
        tailnet.starts_with("http://box.tail1234.ts.net:7420/#pair="),
        "{tailnet}"
    );
    assert_ne!(default, tailnet.replace("box.tail1234.ts.net", "127.0.0.1"));
    assert!(!default.contains(&token) && !tailnet.contains(&token));

    let bad_host = pair(dir.path(), Some("evil.com/#x")).await;

    assert!(!bad_host.status.success());
    assert!(text(&bad_host.stdout).is_empty(), "no code on bad input");
}

#[tokio::test]
async fn pair_without_a_token_file_fails_clearly() {
    let dir = tempfile::tempdir().unwrap();
    let output = pair(dir.path(), None).await;

    assert!(!output.status.success());
    assert!(text(&output.stderr).contains("has no token yet"));
}

#[tokio::test]
async fn public_binds_are_refused_before_anything_starts() {
    let dir = tempfile::tempdir().unwrap();

    for bind in ["0.0.0.0:0", "[::]:0", "8.8.8.8:7420"] {
        let stderr = serve_refused(dir.path(), bind).await;

        assert!(stderr.contains("unencrypted"), "{stderr}");
        assert!(stderr.contains("--allow-public-bind"), "{stderr}");
    }

    assert!(!dir.path().join("token").exists(), "refused before setup");
}

#[tokio::test]
async fn version_prints_the_crate_version() {
    let output = markhor_cli(&["--version"]).await;

    assert!(output.status.success());
    assert_eq!(
        text(&output.stdout),
        format!("markhor {}", env!("CARGO_PKG_VERSION"))
    );
}
