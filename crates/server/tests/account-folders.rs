#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::accounts::{accounts, start};

#[tokio::test]
async fn an_account_on_a_folder_the_user_already_has_keeps_that_folder_and_makes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let own = std::fs::canonicalize(dir.path())
        .unwrap()
        .join("my-codex-folder");

    std::fs::create_dir(&own).unwrap();

    let reply = client
        .post(
            "/v1/accounts",
            &json!({ "harness": "codex", "label": "Mine", "folder": own }),
        )
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(
        reply.value()["account"]["folder"],
        json!(std::fs::canonicalize(&own).unwrap())
    );
    assert!(!world.server.data_dir.join("accounts").exists());
    assert_eq!(std::fs::read_dir(&own).unwrap().count(), 0);

    let twice = client
        .post(
            "/v1/accounts",
            &json!({ "harness": "codex", "label": "Mine 2", "folder": own }),
        )
        .await;

    assert_eq!(twice.status, 400, "{}", twice.body);
    world.server.stop();
}

#[tokio::test]
async fn a_symlinked_account_folder_is_refused_and_nothing_is_added() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let base = std::fs::canonicalize(dir.path()).unwrap();
    let real = base.join("real");
    let link = base.join("link");

    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let reply = client
        .post(
            "/v1/accounts",
            &json!({ "harness": "codex", "label": "Linked", "folder": link }),
        )
        .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(reply.body.contains("symlink"));
    assert!(accounts(&client, false).await.accounts.is_empty());
    world.server.stop();
}

#[tokio::test]
async fn a_folder_with_no_row_is_listed_as_found_not_added() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let orphan = std::fs::canonicalize(&world.server.data_dir)
        .unwrap()
        .join("accounts/pi/01920000-0000-7000-8000-00000000a099");

    std::fs::create_dir_all(&orphan).unwrap();

    let list = accounts(&client, false).await;

    assert!(list.accounts.is_empty());
    assert_eq!(list.found.len(), 1);
    assert_eq!(list.found[0].folder, orphan.display().to_string());
    world.server.stop();
}
