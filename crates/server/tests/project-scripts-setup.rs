#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::project_script::{ProjectScripts, ScriptRunStatus, ScriptTrigger};
use serde_json::json;

use support::script_flow::{ended, runs, script, set_scripts};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn a_worktree_chat_runs_setup_in_its_own_folder_and_shows_the_output() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let setup = script(
        "setup",
        "pwd > ran.txt; echo \"root=$MARKHOR_PROJECT_ROOT\"",
        30,
    );

    assert_eq!(
        set_scripts(&client, project, json!([setup])).await.status,
        200
    );

    let (chat, created) = worktree_chat(&client, project).await;
    let run = ended(&client, chat, "setup").await;
    let folder = created["cwd"].as_str().unwrap();

    assert_eq!(run.trigger, ScriptTrigger::Setup);
    assert_eq!(
        (run.status, run.exit_code),
        (ScriptRunStatus::Succeeded, Some(0))
    );
    assert_eq!(run.output.trim(), format!("root={}", repo.display()));
    assert_eq!(
        std::fs::read_to_string(std::path::Path::new(folder).join("ran.txt"))
            .unwrap()
            .trim(),
        folder
    );
    assert!(!repo.join("ran.txt").exists(), "setup ran in the project");
}

#[tokio::test]
async fn a_failing_setup_is_recorded_and_the_chat_still_works() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;
    let setup = script("setup", "echo boom >&2; exit 3", 30);

    set_scripts(&client, project, json!([setup])).await;

    let (chat, _) = worktree_chat(&client, project).await;
    let run = ended(&client, chat, "setup").await;
    let body = json!({ "title": "renamed" });

    assert_eq!(
        (run.status, run.exit_code),
        (ScriptRunStatus::Failed, Some(3))
    );
    assert_eq!(run.output, "boom\n", "stderr joins the output");
    assert_eq!(
        client
            .post(&format!("/v1/conversations/{chat}/title"), &body)
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn only_worktree_chats_trigger_setup() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;

    set_scripts(&client, project, json!([script("setup", "true", 5)])).await;

    let (chat, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert!(runs(&client, chat).await.is_empty());
}

#[tokio::test]
async fn scripts_save_whole_and_bad_lists_store_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;
    let good = json!([
        script("dev", "pnpm dev", 3600),
        script("test", "pnpm test", 600)
    ]);
    let twice = json!([script("dev", "a", 5), script("dev", "b", 5)]);

    assert_eq!(set_scripts(&client, project, good).await.status, 200);

    let refused = set_scripts(&client, project, twice).await;
    let path = format!("/v1/projects/{project}/scripts");
    let saved: ProjectScripts = client.get(&path).await.json();
    let names: Vec<_> = saved
        .scripts
        .iter()
        .map(|each| each.name.as_str())
        .collect();

    assert_eq!(refused.status, 400);
    assert_eq!(error_code(&refused), "invalid");
    assert_eq!(names, ["dev", "test"]);
}
