#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";

async fn rig(server: &TestServer) -> (ConversationId, Client) {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));

    std::fs::write(repo.join("clip.mp3"), LETTERS).unwrap();
    std::fs::write(repo.join("notes.txt"), LETTERS).unwrap();

    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (chat, client)
}

async fn media(
    client: &Client,
    chat: ConversationId,
    path: &str,
    range: Option<&str>,
) -> HttpReply {
    let headers: Vec<(&str, &str)> = range.map(|text| ("Range", text)).into_iter().collect();

    client
        .send(
            "GET",
            &format!("/v1/conversations/{chat}/media?path={path}"),
            &headers,
            None,
        )
        .await
}

#[tokio::test]
async fn media_is_served_whole_or_by_range_and_only_for_audio_and_video() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, client) = rig(&server).await;
    let whole = media(&client, chat, "clip.mp3", None).await;
    let part = media(&client, chat, "clip.mp3", Some("bytes=2-5")).await;
    let tail = media(&client, chat, "clip.mp3", Some("bytes=-3")).await;
    let past = media(&client, chat, "clip.mp3", Some("bytes=26-")).await;
    let text = media(&client, chat, "notes.txt", None).await;

    assert_eq!((whole.status, whole.body.as_str()), (200, LETTERS));
    assert_eq!(whole.header("content-type"), Some("audio/mpeg"));
    assert_eq!(whole.header("accept-ranges"), Some("bytes"));
    assert_eq!((part.status, part.body.as_str()), (206, "cdef"));
    assert_eq!(part.header("content-range"), Some("bytes 2-5/26"));
    assert_eq!((tail.status, tail.body.as_str()), (206, "xyz"));
    assert_eq!(past.status, 416);
    assert_eq!(past.header("content-range"), Some("bytes */26"));
    assert_eq!(text.status, 422);
}

#[tokio::test]
async fn a_media_name_linked_to_another_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, client) = rig(&server).await;
    let repo = home(&server).join("site");

    std::os::unix::fs::symlink("notes.txt", repo.join("song.mp3")).unwrap();

    let linked = media(&client, chat, "song.mp3", None).await;

    assert_eq!(linked.status, 422, "{}", linked.body);
    assert!(!linked.body.contains(LETTERS), "{}", linked.body);
}
