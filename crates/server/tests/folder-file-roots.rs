#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::file_image::FileImage;
use zenro_contract::folder_files::{FileEdit, FileText, FolderFiles, ReadOnlyReason};
use zenro_contract::ids::ConversationId;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

const PNG: [u8; 10] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2];

fn encoded(text: &str) -> String {
    text.replace('/', "%2F")
}

async fn get(client: &Client, chat: ConversationId, route: &str, query: &str) -> HttpReply {
    client
        .get(&format!("/v1/conversations/{chat}/{route}?{query}"))
        .await
}

/* a chat in a repo whose project lists one reference folder */
async fn with_reference(server: &TestServer) -> (PathBuf, PathBuf, ConversationId, Client) {
    let client = server.client();
    let home = home(server);
    let repo = make_repo(&home.join("site"));
    let cards = home.join("samples/cards");

    std::fs::create_dir_all(cards.join("img")).unwrap();
    std::fs::write(cards.join("card.md"), "# card\n").unwrap();
    std::fs::write(cards.join("img/a.png"), PNG).unwrap();

    let project = open_project(&client, &repo).await;
    let update = json!({ "references": [{ "path": cards.to_str().unwrap() }] });
    let updated = client
        .post(&format!("/v1/projects/{project}/update"), &update)
        .await;

    assert_eq!(updated.status, 200, "{}", updated.body);

    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (repo, cards, chat, client)
}

fn root_query(root: &Path, extra: &str) -> String {
    format!("root_id={}{extra}", encoded(root.to_str().unwrap()))
}

#[tokio::test]
async fn a_reference_folder_lists_reads_and_serves_images_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, cards, chat, client) = with_reference(&server).await;
    let id = cards.to_str().unwrap();

    let listed: FolderFiles = get(&client, chat, "files", &root_query(&cards, ""))
        .await
        .json();
    let read: FileText = get(&client, chat, "file", &root_query(&cards, "&path=card.md"))
        .await
        .json();
    let picture: FileImage = get(
        &client,
        chat,
        "image",
        &root_query(&cards, "&path=img%2Fa.png"),
    )
    .await
    .json();

    assert_eq!(listed.files, ["card.md", "img/a.png"]);
    assert_eq!(listed.root_id.as_deref(), Some(id));
    assert_eq!(listed.root, id);
    assert_eq!(
        (read.text.as_str(), read.root_id.as_deref()),
        ("# card\n", Some(id))
    );
    assert_eq!(
        read.edit,
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::ReferenceRoot
        }
    );
    assert_eq!((picture.size, picture.root_id.as_deref()), (10, Some(id)));
}

#[tokio::test]
async fn an_unlisted_root_id_is_refused_on_every_route() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, cards, chat, client) = with_reference(&server).await;
    let slash = format!("{}/", cards.display());
    let outside = home(&server).join("samples");

    for root in [repo.as_path(), outside.as_path(), Path::new("/")] {
        for (route, extra) in [
            ("files", ""),
            ("file", "&path=README.md"),
            ("image", "&path=a.png"),
        ] {
            let reply = get(&client, chat, route, &root_query(root, extra)).await;

            assert_eq!(
                (reply.status, error_code(&reply).as_str()),
                (403, "path_outside_home"),
                "{route} {root:?}"
            );
        }
    }

    let query = format!("root_id={}", encoded(&slash));

    assert_eq!(get(&client, chat, "files", &query).await.status, 403);
}

#[tokio::test]
async fn an_absolute_or_dot_dot_path_cannot_leave_a_reference_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, cards, chat, client) = with_reference(&server).await;
    let site_readme = encoded(repo.join("README.md").to_str().unwrap());

    for path in [site_readme.as_str(), "..%2F..%2Fsite%2FREADME.md"] {
        let reply = get(
            &client,
            chat,
            "file",
            &root_query(&cards, &format!("&path={path}")),
        )
        .await;

        assert_eq!(
            (reply.status, error_code(&reply).as_str()),
            (400, "invalid"),
            "{path}"
        );
    }
}

#[tokio::test]
async fn a_chat_folder_read_names_no_root_and_stays_read_only_while_edits_are_off() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, chat, client) = with_reference(&server).await;
    let off = client
        .post("/v1/settings/file-edits", &json!({ "enabled": false }))
        .await;

    assert_eq!(off.status, 200, "{}", off.body);

    let read: FileText = get(&client, chat, "file", "path=README.md").await.json();
    let listed: FolderFiles = get(&client, chat, "files", "").await.json();

    assert_eq!(read.root_id, None);
    assert_eq!(listed.root_id, None);
    assert_eq!(
        read.edit,
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::EditsDisabled
        }
    );
}

#[tokio::test]
async fn fresh_true_sees_a_new_file_inside_the_cache_window_and_plain_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, _, chat, client) = with_reference(&server).await;
    let first: FolderFiles = get(&client, chat, "files", "").await.json();

    std::fs::write(repo.join("later.md"), "x").unwrap();

    let cached: FolderFiles = get(&client, chat, "files", "").await.json();
    let fresh: FolderFiles = get(&client, chat, "files", "fresh=true").await.json();
    let after: FolderFiles = get(&client, chat, "files", "").await.json();

    assert_eq!(first.files, ["README.md"]);
    assert_eq!(cached.files, ["README.md"]);
    assert_eq!(fresh.files, ["README.md", "later.md"]);
    assert_eq!(after.files, ["README.md", "later.md"]);
}

#[tokio::test]
async fn unknown_query_names_are_refused_not_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, chat, client) = with_reference(&server).await;

    assert_eq!(get(&client, chat, "files", "root=x").await.status, 400);
    assert_eq!(
        get(&client, chat, "image", "path=a.png&root=x")
            .await
            .status,
        400
    );
}
