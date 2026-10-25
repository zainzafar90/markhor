use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::Connection;
use serde_json::json;
use sha2::{Digest, Sha256};
use zenro_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use zenro_contract::adapter::TurnEndStatus;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{ConversationId, ProjectId, RunId};

use crate::support::client::{Client, HttpReply};
use crate::support::control::reached;
use crate::support::flow::{send_new, wait_status};
use crate::support::recovery::database;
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

pub struct Row {
    pub run_id: String,
    pub kind: String,
    pub status: String,
    pub reason: Option<String>,
    pub skipped: i64,
    pub files: i64,
}

/* a git project with one chat in its folder */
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

/* one turn; the edit runs while the agent is mid-stream */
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

    /* the start row exists before the agent does; the journal may lag */
    let run = latest_start(&rig.server.data_dir);

    edit(&rig.repo);
    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, rig.chat, command, settled).await;

    run
}

pub fn latest_start(dir: &Path) -> RunId {
    let text: String = database(dir)
        .query_row(
            "SELECT run_id FROM checkpoints WHERE kind = 'start' ORDER BY checkpoint_id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();

    RunId(text.parse().unwrap())
}

pub fn rows(dir: &Path) -> Vec<Row> {
    let conn = database(dir);
    let mut statement = conn
        .prepare(
            "SELECT run_id, kind, status, reason, skipped, files FROM checkpoints
             ORDER BY checkpoint_id",
        )
        .unwrap();

    statement
        .query_map([], |row| {
            Ok(Row {
                run_id: row.get(0)?,
                kind: row.get(1)?,
                status: row.get(2)?,
                reason: row.get(3)?,
                skipped: row.get(4)?,
                files: row.get(5)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

pub fn row_of(dir: &Path, run: RunId, kind: &str) -> Row {
    rows(dir)
        .into_iter()
        .find(|row| row.run_id == run.to_string() && row.kind == kind)
        .unwrap_or_else(|| panic!("no {kind} checkpoint for {run}"))
}

pub fn summary_of(dir: &Path, run: RunId) -> Vec<(String, String, i64, i64)> {
    let conn: Connection = database(dir);
    let mut statement = conn
        .prepare(
            "SELECT path, kind, added, deleted FROM checkpoint_files WHERE run_id = ?1
             ORDER BY path",
        )
        .unwrap();

    statement
        .query_map([run.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/* every byte under a folder, so any write shows */
pub fn digest(dir: &Path) -> String {
    let mut hasher = Sha256::new();

    feed(dir, dir, &mut hasher);

    format!("{:x}", hasher.finalize())
}

fn feed(root: &Path, dir: &Path, hasher: &mut Sha256) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();

    entries.sort();

    for path in entries {
        hasher.update(
            path.strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .as_bytes(),
        );

        if path.is_dir() {
            feed(root, &path, hasher);
        } else {
            hasher.update(std::fs::read(&path).unwrap());
        }
    }
}

pub async fn preview(rig: &Rig, run: RunId) -> HttpReply {
    let path = format!("/v1/conversations/{}/restore-preview", rig.chat);

    rig.client.post(&path, &json!({ "run_id": run })).await
}

pub async fn restore(rig: &Rig, run: RunId, request: uuid::Uuid, paths: &[&str]) -> HttpReply {
    let path = format!("/v1/conversations/{}/restore", rig.chat);
    let body = json!({ "request_id": request, "run_id": run, "paths": paths });

    rig.client.post(&path, &body).await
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
