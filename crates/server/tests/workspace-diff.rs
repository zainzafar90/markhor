#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffReply};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::flow::create_conversation;
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, new_chat, open_project, worktree_chat};

async fn diff(client: &support::client::Client, chat: ConversationId) -> Value {
    let reply = client.get(&format!("/v1/conversations/{chat}/diff")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.json::<DiffReply>();

    reply.value()
}

fn file<'a>(diff: &'a Value, path: &str) -> &'a Value {
    diff["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path)
        .unwrap_or_else(|| panic!("{path} missing from {diff}"))
}

#[tokio::test]
async fn diff_shows_text_binary_renames_and_big_files() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join("data.json"), "{\"a\": 1}\n".repeat(50)).unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "data"]);

    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("README.md"), "hello there\n").unwrap();
    std::fs::write(folder.join("logo.png"), b"\x89PNG\0\0\0binary").unwrap();
    std::fs::write(
        folder.join("big.txt"),
        "x".repeat(DIFF_FILE_PATCH_CAP_BYTES as usize + 10),
    )
    .unwrap();
    git(&folder, &["mv", "data.json", "moved.json"]);

    let value = diff(&client, chat).await;

    assert_eq!(value["base_branch"], "main");
    assert_eq!(value["base_commit"], git(&repo, &["rev-parse", "main"]));
    assert!(value["branch"].as_str().unwrap().starts_with("markhor/"));
    assert_eq!(value["has_remote"], json!(false));
    assert_eq!(value["truncated"], json!(false));

    let readme = file(&value, "README.md");

    assert_eq!(
        (
            readme["status"].clone(),
            readme["additions"].clone(),
            readme["deletions"].clone()
        ),
        (json!("modified"), json!(1), json!(1))
    );
    assert_eq!(
        readme["patch"]["text"],
        "@@ -1 +1 @@\n-hello\n+hello there\n"
    );
    assert_eq!(
        file(&value, "logo.png")["patch"],
        json!({ "kind": "binary" })
    );
    assert_eq!(file(&value, "logo.png")["additions"], Value::Null);
    assert_eq!(file(&value, "big.txt")["patch"]["kind"], "too_large");

    let moved = file(&value, "moved.json");

    assert_eq!(
        (moved["status"].clone(), moved["old_path"].clone()),
        (json!("renamed"), json!("data.json"))
    );
}

#[tokio::test]
async fn diff_caps_files_and_skips_worktree_folders() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;

    worktree_chat(&client, project).await;

    let (in_folder, created) = new_chat(&client, project, "in_folder").await;

    assert_eq!(created.status, 201);
    assert_eq!(
        diff(&client, in_folder).await["files"],
        json!([]),
        "worktrees are not changes"
    );

    for index in 0..=DIFF_FILE_CAP {
        std::fs::write(repo.join(format!("f{index:04}.txt")), "x\n").unwrap();
    }

    let value = diff(&client, in_folder).await;

    assert_eq!(value["files"].as_array().unwrap().len(), DIFF_FILE_CAP);
    assert_eq!(value["truncated"], json!(true));
    assert_eq!(value["branch"], "main");

    let scratch = create_conversation(&client).await;
    let reply = client
        .get(&format!("/v1/conversations/{scratch}/diff"))
        .await;

    assert_eq!(error_code(&reply), "not_a_git_repo");

    let missing = client
        .get(&format!(
            "/v1/conversations/{}/diff",
            ConversationId::new_v7()
        ))
        .await;

    assert_eq!(error_code(&missing), "not_found");
}

#[tokio::test]
async fn a_typechange_does_not_shift_the_patches_of_later_files() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join("0-file"), "plain\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "plain file"]);

    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    std::fs::remove_file(repo.join("0-file")).unwrap();
    std::os::unix::fs::symlink("elsewhere", repo.join("0-file")).unwrap();
    std::fs::write(repo.join("README.md"), "hello there\n").unwrap();

    let value = diff(&client, chat).await;

    assert_eq!(
        file(&value, "README.md")["patch"]["text"],
        "@@ -1 +1 @@\n-hello\n+hello there\n",
        "git prints a typechange as two sections for one listed path"
    );
}
