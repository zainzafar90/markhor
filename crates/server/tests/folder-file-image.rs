#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use base64ct::{Base64, Encoding};
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::file_image::{FileImage, IMAGE_READ_CAP_BYTES, ImageType};
use markhor_contract::ids::ConversationId;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];

async fn image(client: &Client, chat: ConversationId, path: &str) -> HttpReply {
    let query = format!("path={}", path.replace('/', "%2F"));

    client
        .get(&format!("/v1/conversations/{chat}/image?{query}"))
        .await
}

async fn repo_chat(server: &TestServer) -> (std::path::PathBuf, ConversationId, Client) {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (repo, chat, client)
}

#[tokio::test]
async fn a_png_round_trips_as_base64_with_the_sniffed_type() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = repo_chat(&server).await;

    std::fs::create_dir_all(repo.join("docs")).unwrap();
    std::fs::write(repo.join("docs/shot.dat"), PNG).unwrap();

    let reply = image(&client, chat, "docs/shot.dat").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let read: FileImage = reply.json();

    assert_eq!(read.media_type, ImageType::Png);
    assert_eq!(
        (read.root_id, read.path.as_str(), read.size),
        (None, "docs/shot.dat", 12)
    );
    assert_eq!(Base64::decode_vec(&read.data).unwrap(), PNG);
}

#[tokio::test]
async fn an_svg_with_script_is_sent_as_json_data_typed_svg() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = repo_chat(&server).await;
    let svg = "<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>";

    std::fs::write(repo.join("icon.svg"), svg).unwrap();

    let reply = image(&client, chat, "icon.svg").await;
    let read: FileImage = reply.json();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(
        reply
            .header("content-type")
            .unwrap()
            .starts_with("application/json")
    );
    assert_eq!(read.media_type, ImageType::Svg);
    assert_eq!(Base64::decode_vec(&read.data).unwrap(), svg.as_bytes());
}

#[tokio::test]
async fn a_text_file_named_png_and_an_oversize_image_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = repo_chat(&server).await;
    let mut big = PNG.to_vec();

    big.resize(usize::try_from(IMAGE_READ_CAP_BYTES).unwrap() + 1, 0);
    std::fs::write(repo.join("notes.png"), "words").unwrap();
    std::fs::write(repo.join("big.png"), big).unwrap();

    for (name, code) in [("notes.png", "unsupported"), ("big.png", "file_too_large")] {
        let reply = image(&client, chat, name).await;

        assert_eq!(error_code(&reply), code, "{name}: {}", reply.body);
    }
}

#[tokio::test]
async fn an_image_symlink_out_of_the_folder_and_dot_dot_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = repo_chat(&server).await;
    let outside = home(&server).join("elsewhere.png");

    std::fs::write(&outside, PNG).unwrap();
    std::os::unix::fs::symlink(&outside, repo.join("link.png")).unwrap();

    let escaped = image(&client, chat, "link.png").await;
    let dots = image(&client, chat, "../elsewhere.png").await;
    let absolute = image(&client, chat, outside.to_str().unwrap()).await;

    assert_eq!(
        (escaped.status, error_code(&escaped).as_str()),
        (403, "path_outside_home")
    );
    assert_eq!((dots.status, error_code(&dots).as_str()), (400, "invalid"));
    assert_eq!(
        (absolute.status, error_code(&absolute).as_str()),
        (400, "invalid")
    );
}
