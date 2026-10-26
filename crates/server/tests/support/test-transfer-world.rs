use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{ConversationId, ProjectId, TransferId};

use crate::support::client::Client;
use crate::support::flow::{send_new, wait_status};
use crate::support::hub::{Hub, add_peer, dir, zenro};
use crate::support::server::TestServer;
use crate::support::workspace::{git, home, make_repo, open_project, worktree_chat};

/* a hub (the VPS) and its peer mac, both with a clone of one local bare remote */
pub struct MoveWorld {
    pub root: tempfile::TempDir,
    pub hub: Hub,
    pub hub_adapter: Arc<FakeAdapter>,
    pub mac_adapter: Arc<FakeAdapter>,
    pub bare: PathBuf,
    pub hub_repo: PathBuf,
    pub mac_repo: PathBuf,
    pub hub_project: ProjectId,
    pub mac_project: ProjectId,
}

pub async fn move_world() -> MoveWorld {
    let root = tempfile::tempdir().unwrap();
    let hub_adapter = FakeAdapter::new(Barriers::new());
    let mac_adapter = FakeAdapter::new(Barriers::new());
    let hub = Hub::start_with(root.path(), hub_adapter.clone(), mac_adapter.clone());
    let bare = root.path().join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare", "-b", "main"]);

    let hub_repo = make_repo(&home(&hub.hub).join("site"));

    git(&hub_repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    git(&hub_repo, &["push", "-q", "-u", "origin", "main"]);

    let mac_repo = home(&hub.mac).join("site");

    git(
        root.path(),
        &["clone", "-q", bare.to_str().unwrap(), mac_repo.to_str().unwrap()],
    );

    let mac_repo = std::fs::canonicalize(mac_repo).unwrap();
    let hub_project = open_project(&hub.hub.client(), &hub_repo).await;
    let mac_project = open_project(&hub.mac.client(), &mac_repo).await;

    MoveWorld {
        root,
        hub,
        hub_adapter,
        mac_adapter,
        bare,
        hub_repo,
        mac_repo,
        hub_project,
        mac_project,
    }
}

pub fn peer(name: &str) -> Value {
    json!({ "kind": "peer", "peer_id": name })
}

pub fn local() -> Value {
    json!({ "kind": "local" })
}

/* a worktree chat on the hub with `turns` finished turns and its branch pushed */
pub async fn pushed_chat(world: &MoveWorld, turns: usize) -> (ConversationId, PathBuf) {
    let client = world.hub.hub.client();
    let (chat, created) = worktree_chat(&client, world.hub_project).await;
    let folder = PathBuf::from(created["cwd"].as_str().unwrap());

    for turn in 0..turns {
        let command = send_new(&client, chat, &format!("prompt {turn}")).await;

        wait_status(&client, chat, command, CommandStatus::Completed).await;
    }

    std::fs::write(folder.join("committed.txt"), "committed\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "work"]);

    let branch = git(&folder, &["branch", "--show-current"]);

    git(&folder, &["push", "-q", "-u", "origin", &branch]);

    (chat, folder)
}

/* a tracked edit and a new file: the changes a move carries as a patch */
pub fn dirty(folder: &Path) {
    std::fs::write(folder.join("README.md"), "hello\nedited on the vps\n").unwrap();
    std::fs::write(folder.join("fresh.txt"), "untracked\n").unwrap();
}

pub async fn preview(client: &Client, chat: ConversationId, source: Value, target: Value) -> Value {
    let body = json!({ "conversation_id": chat, "source": source, "target": target });
    let reply = client.post("/v1/transfers/preview", &body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn start_move(
    client: &Client,
    chat: ConversationId,
    source: Value,
    target: Value,
) -> (TransferId, Value) {
    let transfer = TransferId::new_v7();
    let body = json!({
        "transfer_id": transfer, "conversation_id": chat, "source": source, "target": target
    });
    let reply = client.post("/v1/transfers", &body).await;

    assert!(reply.status == 200 || reply.status == 202, "{}", reply.body);

    (transfer, reply.value())
}

/* polls the hub until the move reaches one of the states */
pub async fn wait_move(client: &Client, transfer: TransferId, states: &[&str]) -> Value {
    let started = Instant::now();

    loop {
        let reply = client.get(&format!("/v1/transfers/{transfer}")).await;
        let view = reply.value();

        if states.iter().any(|state| view["state"] == *state) {
            return view;
        }

        assert!(
            started.elapsed() < Duration::from_secs(60),
            "move stayed {} ({})",
            view["state"],
            view["reason"]
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

pub async fn chats(client: &Client, archived: bool) -> Vec<Value> {
    let reply = client
        .get(&format!("/v1/conversations?archived={archived}"))
        .await;

    reply.value()["conversations"].as_array().unwrap().clone()
}

pub async fn chat_of(client: &Client, chat: ConversationId) -> Option<Value> {
    for archived in [false, true] {
        let found = chats(client, archived)
            .await
            .into_iter()
            .find(|each| each["conversation_id"] == json!(chat));

        if found.is_some() {
            return found;
        }
    }

    None
}

/* true once the agent has been started this many times */
pub async fn wait_starts(adapter: &FakeAdapter, count: usize) -> bool {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(15) {
        if adapter.starts().len() >= count {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

/* another machine the hub can reach, to prove the hub relays between two peers */
pub fn add_peer_server(world: &MoveWorld, name: &str) -> TestServer {
    let server = TestServer::start(
        &world.root.path().join(name),
        FakeAdapter::new(Barriers::new()),
    );

    pair_peer(world, name, &server);

    server
}

/* teaches the hub a machine's address and a fresh token, e.g. after a restart */
pub fn pair_peer(world: &MoveWorld, name: &str, server: &TestServer) {
    let args = ["device", "add", "hub", "--data-dir", dir(&server.data_dir)];
    let token = zenro(&args).unwrap();

    add_peer(
        world.root.path(),
        &world.hub.hub,
        name,
        &format!("http://{}", server.addr),
        &token,
    );
}
