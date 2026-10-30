use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use markhor_contract::git_status::GitStatusReply;
use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::Value;

use crate::support::binary::{Binary, spawn_markhor_with};
use crate::support::client::{Client, HttpReply};
pub use crate::support::fake_gh::{FakeGh, install_fake_gh};
use crate::support::server::TestServer;
use crate::support::workspace::{git, home, make_repo, open_project};

const GITHUB_URL: &str = "https://github.com/zain/site.git";

pub async fn git_post(
    client: &Client,
    chat: ConversationId,
    action: &str,
    body: &Value,
) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/git/{action}"), body)
        .await
}

/* mirrors what the ship bar sends */
pub async fn merge_body(client: &Client, chat: ConversationId, extra: Value) -> Value {
    let refreshed = git_post(client, chat, "refresh", &serde_json::json!({})).await;
    let seen = refreshed.value()["pr"].clone();

    assert!(seen["head"].is_string(), "refresh shows no head: {seen}");

    let mut body = serde_json::json!({ "pr_number": seen["number"], "head": seen["head"] });

    for (key, value) in extra.as_object().into_iter().flatten() {
        body[key] = value.clone();
    }

    body
}

pub async fn git_status(client: &Client, chat: ConversationId) -> GitStatusReply {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/git/status"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

/* a project with a local bare remote named `name` */
pub fn repo_with_remote(server: &TestServer, name: &str) -> (PathBuf, PathBuf) {
    let home = home(server);
    let bare = home.join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare", "-b", "main"]);

    let repo = make_repo(&home.join("site"));

    git(&repo, &["remote", "add", name, bare.to_str().unwrap()]);
    git(&repo, &["push", "-q", "-u", name, "main"]);

    (repo, bare)
}

pub fn write_hook(repo: &Path, name: &str, script: &str) {
    let path = repo.join(".git/hooks").join(name);

    std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/* answers every request 401, so git reports a credential refusal */
pub fn refusing_remote() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buffer = [0_u8; 4096];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(
                b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"x\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });

    format!("http://zain:ghp_SECRETTOKEN1234567890@127.0.0.1:{port}/r.git")
}

pub struct GhWorld {
    pub binary: Binary,
    pub gh: FakeGh,
    pub repo: PathBuf,
    pub bare: PathBuf,
    pub project: ProjectId,
}

const IDENTITY: &str = "[user]\n\tname = Markhor Test\n\temail = test@markhor.invalid\n";

pub async fn serve_with_gh(data: &Path, root: &Path) -> GhWorld {
    serve_with_config(data, root, IDENTITY).await
}

/* a binary with a fake gh and a GitHub-looking origin that pushes to a local bare repo */
pub async fn serve_with_config(data: &Path, root: &Path, gitconfig: &str) -> GhWorld {
    serve_with_env(data, root, gitconfig, &[]).await
}

/* extra variables reach the server process, as a user's shell would pass them */
pub async fn serve_with_env(
    data: &Path,
    root: &Path,
    gitconfig: &str,
    extra: &[(&str, &Path)],
) -> GhWorld {
    let home = std::fs::canonicalize(root).unwrap();

    std::fs::write(home.join(".gitconfig"), gitconfig).unwrap();

    let gh = install_fake_gh(&home);
    let mut envs = vec![
        ("HOME", home.as_path()),
        ("PATH", gh.path.as_path()),
        ("FAKE_GH_DIR", gh.state.as_path()),
    ];

    envs.extend_from_slice(extra);

    let binary = spawn_markhor_with(data, &["--harness", "fake"], &envs).await;
    let bare = home.join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare", "-b", "main"]);

    let repo = make_repo(&home.join("site"));
    let rewrite = format!("url.{}.pushInsteadOf", bare.display());

    git(&repo, &["remote", "add", "origin", GITHUB_URL]);
    git(&repo, &["config", &rewrite, GITHUB_URL]);
    git(&repo, &["push", "-q", "-u", "origin", "main"]);

    let project = open_project(&binary.client, &repo).await;

    GhWorld {
        binary,
        gh,
        repo,
        bare,
        project,
    }
}
