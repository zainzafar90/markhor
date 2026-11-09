#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::file_image::{FileImage, ImageType};

use support::server::TestServer;
use support::workspace::{home, make_repo, open_project};

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";

#[tokio::test]
async fn a_project_serves_its_favicon_and_says_not_found_without_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let url = format!("/v1/projects/{project}/icon");
    let none = client.get(&url).await;

    assert_eq!(none.status, 404, "{}", none.body);

    std::fs::create_dir(repo.join("public")).unwrap();
    std::fs::write(repo.join("public/favicon.svg"), SVG).unwrap();

    let found = client.get(&url).await;
    let image: FileImage = found.json();

    assert_eq!(found.status, 200, "{}", found.body);
    assert_eq!(image.path, "public/favicon.svg");
    assert_eq!(image.media_type, ImageType::Svg);
}
