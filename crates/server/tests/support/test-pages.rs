use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use super::client::{Client, HttpReply};
use super::server::TestServer;
use super::workspace::{home, make_repo, new_chat, open_project};

pub const PAGE: &str = "<!doctype html><title>Moons &amp; more</title><p>hello</p>";
pub const DEV: &str = "http://localhost:5173";
pub const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', 0, 0, 0, 13,
];

pub struct PageRig {
    pub server: TestServer,
    pub chat: ConversationId,
    pub client: Client,
    pub anonymous: Client,
    pub repo: PathBuf,
    _dir: tempfile::TempDir,
}

pub async fn page_rig() -> PageRig {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_with(dir.path(), adapter, vec![DEV], None);
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join("index.html"), PAGE).unwrap();
    std::fs::write(repo.join("bare.htm"), "<html><body>x</body></html>").unwrap();

    let project = open_project(&client, &repo).await;
    let (chat, created) = new_chat(&client, project, "in_folder").await;

    assert_eq!(created.status, 201, "{}", created.body);

    PageRig {
        anonymous: server.anonymous(),
        server,
        chat,
        client,
        repo,
        _dir: dir,
    }
}

pub async fn mint(client: &Client, chat: ConversationId, path: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/pages"),
            &json!({ "path": path }),
        )
        .await
}

/* the minted link's url */
pub async fn page_url(rig: &PageRig, path: &str) -> String {
    let reply = mint(&rig.client, rig.chat, path).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let value: Value = reply.value();

    value["url"].as_str().unwrap().to_owned()
}

pub async fn fetch(client: &Client, method: &str, url: &str) -> HttpReply {
    client.send(method, url, &[], None).await
}

/* the wrapper's one-use frame ticket: 32 hex */
pub fn ticket_in(wrapper: &str) -> String {
    let ticket: String = wrapper
        .split_once("/content?")
        .and_then(|(_, query)| query.split_once("t="))
        .map(|(_, rest)| rest.chars().take_while(char::is_ascii_hexdigit).collect())
        .unwrap_or_default();

    assert_eq!(ticket.len(), 32, "{wrapper}");

    ticket
}

/* the child src a fresh wrapper names, else bare */
pub async fn framed_path(client: &Client, url: &str) -> String {
    let wrapper = fetch(client, "GET", url).await;
    let named = wrapper
        .body
        .split_once("<iframe src=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(src, _)| src.replace("&amp;", "&"));

    named.unwrap_or_else(|| match url.split_once('?') {
        Some((page, query)) => format!("{page}/content?{query}"),
        None => format!("{url}/content"),
    })
}

/* the agent's bytes, as the wrapper's frame asks */
pub async fn content(client: &Client, url: &str) -> HttpReply {
    let path = framed_path(client, url).await;

    client
        .send("GET", &path, &[("Sec-Fetch-Dest", "iframe")], None)
        .await
}
