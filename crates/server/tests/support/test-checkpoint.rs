use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::checkpoint::RestoreFile;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use serde_json::json;

pub use crate::support::checkpoint_read::*;
use crate::support::client::{Client, HttpReply};
use crate::support::control::reached;
use crate::support::flow::{send_new, wait_status};
use crate::support::server::TestServer;
use crate::support::workspace::{home, make_repo, new_chat, open_project};

pub struct Rig {
    pub server: TestServer,
    pub adapter: Arc<FakeAdapter>,
    pub barriers: Arc<Barriers>,
    pub client: Client,
    pub repo: PathBuf,
    pub project: ProjectId,
    pub chat: ConversationId,
}

pub async fn rig(dir: &Path) -> Rig {
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir, adapter.clone());
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    Rig {
        server,
        adapter,
        barriers,
        client,
        repo,
        project,
        chat,
    }
}

/* edit runs while the agent is mid-stream */
pub async fn turn(rig: &Rig, edit: impl FnOnce(&Path)) -> RunId {
    turn_ending(
        rig,
        edit,
        TurnEndStatus::Completed,
        CommandStatus::Completed,
    )
    .await
}

pub async fn turn_ending(
    rig: &Rig,
    edit: impl FnOnce(&Path),
    end: TurnEndStatus,
    settled: CommandStatus,
) -> RunId {
    let script = Script::new()
        .session()
        .text("working")
        .barrier(Point::MidStream)
        .end(end, None);

    rig.adapter.push_script(script);
    rig.barriers.arm(Point::MidStream);

    let command = send_new(&rig.client, rig.chat, "go").await;

    reached(&rig.barriers, Point::MidStream).await;

    /* start row exists before agent; journal may lag */
    let run = latest_start(&rig.server.data_dir);

    edit(&rig.repo);
    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, rig.chat, command, settled).await;

    run
}

pub async fn preview(rig: &Rig, run: RunId) -> HttpReply {
    let block = user_block_of(&rig.server.data_dir, run);
    let path = format!("/v1/conversations/{}/rewind-preview", rig.chat);
    let seen = rig.client.post(&path, &json!({ "block_id": block })).await;

    assert_eq!(seen.status, 200, "{}", seen.body);

    let value = seen.value();
    let files = &value["files"];

    if files["state"] != "available" {
        return HttpReply {
            status: 409,
            body: files["reason"].to_string(),
            ..seen
        };
    }

    let body = json!({ "files": files["files"], "skipped": files["skipped"] });

    HttpReply {
        body: body.to_string(),
        ..seen
    }
}

pub async fn restore(rig: &Rig, run: RunId, request: uuid::Uuid, paths: &[&str]) -> HttpReply {
    let path = format!("/v1/conversations/{}/restore", rig.chat);
    let dry = preview(rig, run).await;
    let choices = selected_paths(&dry, paths);
    let body = json!({ "request_id": request, "run_id": run, "paths": choices });

    rig.client.post(&path, &body).await
}

pub fn selected_paths(reply: &HttpReply, paths: &[&str]) -> Vec<serde_json::Value> {
    let value = reply.value();

    paths
        .iter()
        .map(|path| {
            let identity = value["files"]
                .as_array()
                .and_then(|files| files.iter().find(|file| file["path"] == *path))
                .map(|file| file["identity"].clone())
                .unwrap_or_else(|| json!("unavailable"));

            json!({ "path": path, "identity": identity })
        })
        .collect()
}

pub async fn undo(rig: &Rig, request: uuid::Uuid) -> HttpReply {
    let path = format!("/v1/conversations/{}/restore/{request}/undo", rig.chat);

    rig.client.post(&path, &json!({})).await
}

pub fn write(repo: &Path, path: &str, text: &str) {
    let file = repo.join(path);

    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

pub fn read(repo: &Path, path: &str) -> String {
    std::fs::read_to_string(repo.join(path)).unwrap()
}

pub fn files(reply: &HttpReply) -> Vec<(String, String, String)> {
    let files: Vec<RestoreFile> = serde_json::from_value(reply.value()["files"].clone()).unwrap();

    files
        .iter()
        .map(|file| {
            let state = serde_json::to_value(file).unwrap();

            (
                file.path.clone(),
                state["action"].as_str().unwrap().to_owned(),
                state["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/* turn 1: README, new.txt; turn 2: README */
pub async fn two_turns(rig: &Rig) -> (RunId, RunId) {
    let first = turn(rig, |repo| {
        write(repo, "README.md", "turn one\n");
        write(repo, "new.txt", "made by the agent\n");
    })
    .await;
    let second = turn(rig, |repo| write(repo, "README.md", "turn two\n")).await;

    (first, second)
}

/* preview reason for one file */
pub fn reason(reply: &HttpReply, path: &str) -> Option<String> {
    reply.value()["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path)
        .and_then(|file| file["reason"].as_str())
        .map(str::to_owned)
}
