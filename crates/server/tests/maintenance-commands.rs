#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use support::binary::{markhor_cli, spawn_markhor, text};

async fn run(command: &str, dir: &Path, extra: &[&str]) -> std::process::Output {
    let mut args = vec![command, "--data-dir", dir.to_str().unwrap()];

    args.extend_from_slice(extra);
    markhor_cli(&args).await
}

#[tokio::test]
async fn status_of_a_running_server_exits_zero_and_leaks_no_secret() {
    let dir = tempfile::tempdir().unwrap();
    let mut server = spawn_markhor(dir.path()).await;
    let token = server.client.token.clone().unwrap();
    let human = run("status", dir.path(), &[]).await;
    let json = run("status", dir.path(), &["--json"]).await;

    assert_eq!(human.status.code(), Some(0), "{}", text(&human.stderr));
    assert!(text(&human.stdout).starts_with("markhor is running"));
    assert!(text(&human.stdout).contains(&server.client.addr.to_string()));

    let value: serde_json::Value = serde_json::from_str(&text(&json.stdout)).unwrap();

    assert_eq!(value["running"], true);
    assert_eq!(value["listening"], server.client.addr.to_string());
    assert_eq!(value["chats"], 0);

    for output in [&human.stdout, &json.stdout, &human.stderr] {
        let printed = text(output);

        assert!(!printed.contains(&token));
        assert!(!printed.contains("token=") && !printed.contains("pair="));
    }

    server.child.kill().await.unwrap();
}

#[tokio::test]
async fn status_of_a_stopped_store_exits_three_and_reads_the_disk() {
    let dir = tempfile::tempdir().unwrap();
    let mut server = spawn_markhor(dir.path()).await;

    server.child.kill().await.unwrap();
    server.child.wait().await.unwrap();

    let output = run("status", dir.path(), &["--json"]).await;
    let value: serde_json::Value = serde_json::from_str(&text(&output.stdout)).unwrap();

    assert_eq!(output.status.code(), Some(3));
    assert_eq!(value["running"], false);
    assert!(value["schema_version"].as_i64().unwrap() > 0);
    assert!(value["listening"].is_null());
}

#[tokio::test]
async fn compact_refuses_while_serving_then_works_when_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let mut server = spawn_markhor(dir.path()).await;
    let refused = run("compact", dir.path(), &[]).await;

    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("stop that server before compacting"));

    server.child.kill().await.unwrap();
    server.child.wait().await.unwrap();

    let done = run("compact", dir.path(), &[]).await;

    assert!(done.status.success(), "{}", text(&done.stderr));
    assert!(text(&done.stdout).starts_with("compacted the store:"));
}

#[tokio::test]
async fn doctor_reports_each_check_exits_by_worst_level_and_leaks_no_secret() {
    let dir = tempfile::tempdir().unwrap();
    let mut server = spawn_markhor(dir.path()).await;
    let token = server.client.token.clone().unwrap();
    let json = run("doctor", dir.path(), &["--json"]).await;
    let human = run("doctor", dir.path(), &[]).await;
    let value: serde_json::Value = serde_json::from_str(&text(&json.stdout)).unwrap();
    let checks = value["checks"].as_array().unwrap();
    let named = |name: &str| checks.iter().find(|c| c["name"] == name).unwrap();

    assert_eq!(named("token file")["level"], "pass");
    assert_eq!(named("server")["level"], "pass");
    assert_eq!(named("schema")["level"], "pass");
    assert_eq!(json.status.code().map(i64::from), value["code"].as_i64());
    assert!(matches!(json.status.code(), Some(0..=2)));
    assert_eq!(human.status.code(), json.status.code());

    for output in [&human.stdout, &json.stdout, &human.stderr] {
        let printed = text(output);

        assert!(!printed.contains(&token));
        assert!(!printed.contains("token=") && !printed.contains("pair="));
    }

    server.child.kill().await.unwrap();
}
