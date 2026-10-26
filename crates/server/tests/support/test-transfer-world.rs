use std::path::{Path, PathBuf};
use std::sync::Arc;

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{ConversationId, ProjectId};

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

    git(
        &hub_repo,
        &["remote", "add", "origin", bare.to_str().unwrap()],
    );
    git(&hub_repo, &["push", "-q", "-u", "origin", "main"]);

    let mac_repo = home(&hub.mac).join("site");

    git(
        root.path(),
        &[
            "clone",
            "-q",
            bare.to_str().unwrap(),
            mac_repo.to_str().unwrap(),
        ],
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

/* another machine the hub can reach, to prove the hub relays between two peers */
pub fn add_peer_server(world: &MoveWorld, name: &str) -> TestServer {
    let server = TestServer::start(
        &world.root.path().join(name),
        FakeAdapter::new(Barriers::new()),
    );

    pair_peer(world.root.path(), &world.hub.hub, name, &server);

    server
}

/* teaches the hub a machine's address and a fresh token, e.g. after a restart */
pub fn pair_peer(root: &Path, hub: &TestServer, name: &str, server: &TestServer) {
    let args = ["device", "add", "hub", "--data-dir", dir(&server.data_dir)];
    let token = zenro(&args).unwrap();

    add_peer(root, hub, name, &format!("http://{}", server.addr), &token);
}
