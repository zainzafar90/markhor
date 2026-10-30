use std::path::{Path, PathBuf};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use markhor_contract::project_search::ProjectSearchResults;

use crate::support::client::{Client, HttpReply};
use crate::support::server::TestServer;
use crate::support::workspace::{home, make_repo, new_chat, open_project};

pub fn start(dir: &Path) -> TestServer {
    TestServer::start(dir, FakeAdapter::new(Barriers::new()))
}

pub async fn search(client: &Client, chat: ConversationId, params: &str) -> HttpReply {
    client
        .get(&format!("/v1/conversations/{chat}/project-search?{params}"))
        .await
}

pub async fn found(client: &Client, chat: ConversationId, params: &str) -> ProjectSearchResults {
    let reply = search(client, chat, params).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub fn paths(results: &ProjectSearchResults) -> Vec<&str> {
    results
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect()
}

pub async fn repo_chat(
    client: &Client,
    server: &TestServer,
    name: &str,
) -> (ConversationId, PathBuf) {
    let repo = make_repo(&home(server).join(name));
    let project = open_project(client, &repo).await;
    let (chat, _) = new_chat(client, project, "in_folder").await;

    (chat, repo)
}

/* warm until the folder's index is built; searches then run from memory */
pub async fn warmed(client: &Client, chat: ConversationId) {
    for _ in 0..200 {
        let reply = client
            .post(
                &format!("/v1/conversations/{chat}/project-search/warm"),
                &serde_json::json!({}),
            )
            .await;

        assert_eq!(reply.status, 200, "{}", reply.body);

        if reply.value()["state"] == "ready" {
            return;
        }

        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    panic!("the index never became ready");
}
