#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::PermissionsExt;

use serde_json::json;
use support::accounts::{accounts, add, added, chat_on, remove, rename, start};
use zenro_contract::agent_cli::SignInState;

#[tokio::test]
async fn adding_an_account_makes_an_empty_owner_only_folder_under_the_data_dir() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let folder = std::path::PathBuf::from(account["folder"].as_str().unwrap());
    let id = account["account_id"].as_str().unwrap();

    assert!(folder.ends_with(format!("accounts/claude/{id}")));
    assert!(folder.starts_with(std::fs::canonicalize(&world.server.data_dir).unwrap()));
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    assert_eq!(
        std::fs::metadata(&folder).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        account["login_command"],
        json!(format!(
            "CLAUDE_CONFIG_DIR='{}' claude auth login",
            folder.display()
        ))
    );
    assert_eq!(account["chats"], json!(0));
    world.server.stop();
}

#[tokio::test]
async fn an_account_reads_signed_out_until_the_cli_sees_a_login_in_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;

    assert_eq!(account["sign_in"], json!("signed_out"));

    let folder = account["folder"].as_str().unwrap();

    std::fs::write(format!("{folder}/signed-in"), "").unwrap();

    let cached = accounts(&client, false).await;
    let fresh = accounts(&client, true).await;

    assert_eq!(cached.accounts[0].sign_in, SignInState::SignedOut);
    assert_eq!(fresh.accounts[0].sign_in, SignInState::SignedIn);
    assert_eq!(
        fresh.accounts[0].signed_in_as.as_deref(),
        Some("work@example.com")
    );
    world.server.stop();
}

#[tokio::test]
async fn a_second_account_with_the_same_name_for_one_agent_is_refused_but_another_agent_may_reuse_it()
 {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "Work").await;

    let again = add(&client, "claude", "work").await;

    assert_eq!(again.status, 409, "{}", again.body);
    assert_eq!(again.value()["error"], json!("account_exists"));
    assert_eq!(add(&client, "codex", "Work").await.status, 201);
    world.server.stop();
}

#[tokio::test]
async fn an_account_needs_a_clean_name_a_supported_agent_and_a_real_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let file = dir.path().join("a-file");

    std::fs::write(&file, "").unwrap();

    for body in [
        json!({ "harness": "claude", "label": "  " }),
        json!({ "harness": "claude", "label": "a\nb" }),
        json!({ "harness": "opencode", "label": "Work" }),
        json!({ "harness": "claude", "label": "Work", "folder": "relative" }),
        json!({ "harness": "claude", "label": "Work", "folder": "/no/such/folder" }),
        json!({ "harness": "claude", "label": "Work", "folder": file }),
        json!({ "harness": "claude", "label": "Work", "extra": 1 }),
    ] {
        let reply = client.post("/v1/accounts", &body).await;

        assert_eq!(reply.status, 400, "{body}: {}", reply.body);
    }

    assert!(accounts(&client, false).await.accounts.is_empty());
    world.server.stop();
}

#[tokio::test]
async fn an_account_on_a_folder_the_user_already_has_keeps_that_folder_and_makes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let own = dir.path().join("my-codex-folder");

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
async fn an_account_can_be_renamed_and_the_old_name_is_free_again() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let renamed = rename(&client, id, "Team").await;

    assert_eq!(renamed.status, 200, "{}", renamed.body);
    assert_eq!(renamed.value()["account"]["label"], json!("Team"));
    assert_eq!(add(&client, "claude", "Work").await.status, 201);
    world.server.stop();
}

#[tokio::test]
async fn removing_an_account_with_chats_is_refused_and_after_archiving_it_keeps_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let folder = account["folder"].as_str().unwrap();
    let chat = chat_on(&client, "claude", id).await;
    let refused = remove(&client, id).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], json!("account_in_use"));
    assert_eq!(
        refused.value()["message"],
        json!("1 chat uses Work; archive them first")
    );

    let archive = client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    assert_eq!(archive.status, 200, "{}", archive.body);

    let removed = remove(&client, id).await;

    assert_eq!(removed.status, 200, "{}", removed.body);
    assert_eq!(removed.value()["folder"], json!(folder));
    assert!(std::path::Path::new(folder).is_dir());
    assert!(accounts(&client, false).await.accounts.is_empty());
    assert_eq!(remove(&client, id).await.status, 404);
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
