#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";

struct Rig {
    chat: ConversationId,
    client: Client,
    anonymous: Client,
    repo: PathBuf,
}

async fn rig(server: &TestServer) -> Rig {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));

    for name in ["clip.mp3", "talk.mp4", "notes.txt", "paper.pdf"] {
        std::fs::write(repo.join(name), LETTERS).unwrap();
    }

    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let anonymous = Client {
        token: None,
        ..client.clone()
    };

    Rig {
        chat,
        client,
        anonymous,
        repo,
    }
}

async fn mint(client: &Client, chat: ConversationId, path: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/media/link?path={path}"),
            &json!({}),
        )
        .await
}

async fn link_path(rig: &Rig, path: &str) -> String {
    let reply = mint(&rig.client, rig.chat, path).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let value: Value = reply.value();

    assert_eq!(value["size"], 26);
    value["path"].as_str().unwrap().to_owned()
}

async fn read(client: &Client, path: &str, range: Option<&str>) -> HttpReply {
    let headers: Vec<(&str, &str)> = range.map(|text| ("Range", text)).into_iter().collect();

    client.send("GET", path, &headers, None).await
}

#[tokio::test]
async fn a_link_streams_one_media_file_by_range_without_a_bearer() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rig = rig(&server).await;
    let link = link_path(&rig, "clip.mp3").await;
    let whole = read(&rig.anonymous, &link, None).await;
    let part = read(&rig.anonymous, &link, Some("bytes=2-5")).await;
    let past = read(&rig.anonymous, &link, Some("bytes=26-")).await;
    let video = link_path(&rig, "talk.mp4").await;

    assert!(link.starts_with("/v1/media-links/"));
    assert_eq!((whole.status, whole.body.as_str()), (200, LETTERS));
    assert_eq!(whole.header("content-type"), Some("audio/mpeg"));
    assert_eq!(whole.header("cache-control"), Some("no-store"));
    assert_eq!(whole.header("referrer-policy"), Some("no-referrer"));
    assert_eq!((part.status, part.body.as_str()), (206, "cdef"));
    assert_eq!(part.header("content-range"), Some("bytes 2-5/26"));
    assert_eq!(past.status, 416);
    assert_eq!(
        read(&rig.anonymous, &video, None)
            .await
            .header("content-type"),
        Some("video/mp4")
    );
}

#[tokio::test]
async fn unknown_ids_non_media_and_unsigned_mints_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rig = rig(&server).await;
    let unknown = "/v1/media-links/0123456789abcdef0123456789abcdef";

    assert_eq!(read(&rig.anonymous, unknown, None).await.status, 404);
    assert_eq!(
        read(&rig.anonymous, "/v1/media-links/nope", None)
            .await
            .status,
        404
    );
    assert_eq!(mint(&rig.client, rig.chat, "notes.txt").await.status, 422);
    assert_eq!(mint(&rig.client, rig.chat, "paper.pdf").await.status, 422);
    assert_eq!(mint(&rig.anonymous, rig.chat, "clip.mp3").await.status, 401);
}

#[tokio::test]
async fn a_link_never_reaches_outside_the_chat_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rig = rig(&server).await;
    let outside = home(&server).join("secret.mp3");

    std::fs::write(&outside, "secret").unwrap();

    let escape = mint(&rig.client, rig.chat, "..%2Fsecret.mp3").await;
    let link = link_path(&rig, "clip.mp3").await;

    std::fs::remove_file(rig.repo.join("clip.mp3")).unwrap();
    std::os::unix::fs::symlink(&outside, rig.repo.join("clip.mp3")).unwrap();

    let swapped = read(&rig.anonymous, &link, None).await;

    assert_eq!(escape.status, 400, "{}", escape.body);
    assert_ne!(swapped.status, 200);
    assert!(!swapped.body.contains("secret"), "{}", swapped.body);
}

fn swap(rig: &Rig, name: &str, target: &str) {
    std::fs::remove_file(rig.repo.join(name)).unwrap();
    std::os::unix::fs::symlink(target, rig.repo.join(name)).unwrap();
}

#[tokio::test]
async fn a_link_refuses_a_swap_to_another_file_inside_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rig = rig(&server).await;

    std::fs::write(rig.repo.join(".env"), "SECRET=1").unwrap();
    std::os::unix::fs::symlink(".env", rig.repo.join("song.mp3")).unwrap();

    let named = mint(&rig.client, rig.chat, "song.mp3").await;
    let link = link_path(&rig, "clip.mp3").await;

    swap(&rig, "clip.mp3", ".env");

    let leaked = read(&rig.anonymous, &link, None).await;

    swap(&rig, "clip.mp3", "talk.mp4");

    let moved = read(&rig.anonymous, &link, None).await;

    assert_eq!(named.status, 422, "{}", named.body);
    assert_ne!(leaked.status, 200);
    assert!(!leaked.body.contains("SECRET"), "{}", leaked.body);
    assert_eq!(moved.status, 404, "{}", moved.body);
}

#[tokio::test]
async fn junk_ids_never_spend_the_playback_budget() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rig = rig(&server).await;
    let link = link_path(&rig, "clip.mp3").await;
    let mut junk = Vec::new();

    for _ in 0..130 {
        junk.push(
            read(&rig.anonymous, "/v1/media-links/nope", None)
                .await
                .status,
        );
    }

    assert_eq!(junk.first(), Some(&404));
    assert_eq!(junk.last(), Some(&429));
    assert_eq!(read(&rig.anonymous, &link, None).await.status, 200);
}
