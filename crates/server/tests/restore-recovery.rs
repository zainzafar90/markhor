#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::HANG_DIRECTIVE;
use markhor_contract::command::CommandStatus;
use markhor_contract::search::{SearchHitKind, SearchResults};

use support::binary::{markhor_backup, markhor_restore, spawn_markhor, text};
use support::flow::{command_status, create_conversation, send_new, wait_status};

#[tokio::test]
async fn a_restored_backup_boots_through_recovery_with_working_search() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("markhor.backup");
    let mut server = spawn_markhor(dir.path()).await;
    let client = server.client.clone();
    let searched = create_conversation(&client).await;
    let hanging = create_conversation(&client).await;
    let done = send_new(&client, searched, "zebra crossing notes").await;

    wait_status(&client, searched, done, CommandStatus::Completed).await;

    let running = send_new(&client, hanging, &format!("{HANG_DIRECTIVE} mid-run")).await;

    wait_status(&client, hanging, running, CommandStatus::Running).await;
    assert!(markhor_backup(dir.path(), &file).await.status.success());
    server.child.kill().await.unwrap();

    let restored = markhor_restore(dir.path(), &file).await;

    assert!(restored.status.success(), "{}", text(&restored.stderr));

    let server = spawn_markhor(dir.path()).await;
    let client = server.client.clone();

    assert_eq!(
        command_status(&client, hanging, running).await,
        CommandStatus::DispatchUnknown,
        "boot recovery marks the interrupted run"
    );

    let found: SearchResults = client.get("/v1/search?q=zebra").await.json();
    let kinds: Vec<SearchHitKind> = found.hits.iter().map(|hit| hit.kind).collect();

    assert!(kinds.contains(&SearchHitKind::UserText), "{kinds:?}");
    assert!(found.hits.iter().all(|hit| hit.conversation_id == searched));
    assert!(found.hits.iter().all(|hit| hit.snippet.contains("zebra")));
}
