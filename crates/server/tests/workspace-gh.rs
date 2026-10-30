#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::json;

use support::binary::{Binary, spawn_markhor_with};
use support::workspace::{error_code, make_repo};

const PLAIN_PATH: &str = "/usr/bin:/bin";

fn gh_on(path: &str) -> bool {
    std::env::split_paths(path).any(|dir| dir.join("gh").is_file())
}

/* a binary with its own HOME and identity */
async fn serve(dir: &Path, home: &Path, extra: &[(&str, &Path)]) -> Binary {
    std::fs::write(
        home.join(".gitconfig"),
        "[user]\n\tname = Markhor Test\n\temail = test@markhor.invalid\n",
    )
    .unwrap();

    let mut envs = vec![("HOME", home)];

    envs.extend_from_slice(extra);
    spawn_markhor_with(dir, &["--harness", "fake"], &envs).await
}

/* a no-remote worktree chat with one change */
async fn dirty_chat(binary: &Binary, home: &Path) -> ConversationId {
    let client = &binary.client;
    let repo = make_repo(&home.join("site"));
    let project = ProjectId::new_v7();
    let opened = client
        .post(
            "/v1/projects/open",
            &json!({ "project_id": project, "path": repo, "default_harness": "fake" }),
        )
        .await;

    assert_eq!(opened.status, 201, "{}", opened.body);

    let chat = ConversationId::new_v7();
    let created = client
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": chat, "project_id": project, "mode": "worktree" }),
        )
        .await;

    assert_eq!(created.status, 201, "{}", created.body);
    std::fs::write(
        Path::new(created.value()["cwd"].as_str().unwrap()).join("x.txt"),
        "x\n",
    )
    .unwrap();

    chat
}

#[tokio::test]
async fn publish_without_gh_on_path_is_gh_missing() {
    if gh_on(PLAIN_PATH) {
        eprintln!("skipped: gh is on {PLAIN_PATH}");

        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(home.path()).unwrap();
    let binary = serve(dir.path(), &home, &[("PATH", Path::new(PLAIN_PATH))]).await;
    let chat = dirty_chat(&binary, &home).await;
    let reply = binary
        .client
        .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
        .await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "gh_missing".to_owned()),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn publish_with_gh_logged_out_says_so() {
    let path = std::env::var("PATH").unwrap_or_default();

    if !gh_on(&path)
        || std::env::var_os("GH_TOKEN").is_some()
        || std::env::var_os("GITHUB_TOKEN").is_some()
    {
        eprintln!("skipped: needs gh and no GH_TOKEN");

        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(home.path()).unwrap();
    let config = home.join("gh-config");

    std::fs::create_dir_all(&config).unwrap();

    let binary = serve(dir.path(), &home, &[("GH_CONFIG_DIR", &config)]).await;
    let chat = dirty_chat(&binary, &home).await;
    let reply = binary
        .client
        .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
        .await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "gh_logged_out".to_owned()),
        "{}",
        reply.body
    );
}
