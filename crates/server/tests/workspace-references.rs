#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::flow::{page, send_new, wait_status};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn the_first_turn_carries_one_line_per_reference() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let home = home(&server);
    let repo = make_repo(&home.join("site"));
    let cards = home.join("samples/cards");
    let landing = home.join("samples/landing");

    std::fs::create_dir_all(&cards).unwrap();
    std::fs::create_dir_all(&landing).unwrap();

    let project = open_project(&client, &repo).await;
    let references = json!({ "references": [
        { "path": cards, "hint": "card patterns are in src/components/cards" },
        { "path": landing },
    ] });
    let updated = client
        .post(&format!("/v1/projects/{project}/update"), &references)
        .await;

    assert_eq!(updated.status, 200, "{}", updated.body);
    std::fs::remove_dir(&landing).unwrap();

    let (chat, created) = new_chat(&client, project, "in_folder").await;

    assert_eq!(created.status, 201);

    let first = send_new(&client, chat, "build the page").await;

    wait_status(&client, chat, first, CommandStatus::Completed).await;

    let second = send_new(&client, chat, "and the footer").await;

    wait_status(&client, chat, second, CommandStatus::Completed).await;

    let starts = adapter.starts();
    let line = format!(
        "Reference (read-only): {} — card patterns are in src/components/cards",
        cards.display()
    );

    assert_eq!(
        starts[0].text,
        format!("{line}\n\nbuild the page"),
        "missing folder skipped"
    );
    assert_eq!(starts[0].references.len(), 1);
    assert_eq!(starts[0].cwd, repo.to_str().unwrap());
    assert_eq!(starts[1].text, "and the footer", "only the first turn");

    let stored = page(&client, chat).await;
    let user_texts: Vec<String> = stored
        .blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(
        user_texts,
        ["and the footer", "build the page"],
        "stored as typed"
    );
}
