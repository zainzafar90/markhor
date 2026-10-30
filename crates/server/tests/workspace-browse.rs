#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::browse::BrowsePage;

use support::server::TestServer;
use support::workspace::{error_code, home, make_repo};

#[tokio::test]
async fn browse_pages_children_and_never_leaves_home() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);
    let projects = home.join("projects");

    std::fs::create_dir_all(projects.join("Scratchpad")).unwrap();
    std::fs::create_dir_all(projects.join(".secret")).unwrap();
    std::fs::write(projects.join("notes.md"), "n").unwrap();
    make_repo(&projects.join("markhor-site"));
    std::os::unix::fs::symlink(outside.path(), projects.join("away")).unwrap();
    std::os::unix::fs::symlink(projects.join("markhor-site"), projects.join("linked")).unwrap();
    std::os::unix::fs::symlink(projects.join("nowhere"), projects.join("dangling")).unwrap();
    std::os::unix::fs::symlink(outside.path(), home.join("escape")).unwrap();

    let page: BrowsePage = client.get("/v1/browse?path=projects").await.json();
    let names: Vec<_> = page
        .entries
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();

    assert_eq!(page.home, home.to_str().unwrap());
    assert_eq!(page.path, "projects");
    assert_eq!(names, ["linked", "markhor-site", "notes.md", "Scratchpad"]);
    assert!(
        page.entries[0].is_dir && page.entries[0].is_git_repo,
        "links followed"
    );
    assert!(!page.entries[2].is_dir);
    assert!(page.entries[1].is_git_repo);
    assert_eq!(page.next_cursor, None);

    let first: BrowsePage = client.get("/v1/browse?path=projects&limit=2").await.json();
    let cursor = first.next_cursor.clone().unwrap();
    let second: BrowsePage = client
        .get(&format!("/v1/browse?path=projects&limit=2&cursor={cursor}"))
        .await
        .json();
    let paged: Vec<_> = first
        .entries
        .iter()
        .chain(&second.entries)
        .map(|e| e.name.as_str())
        .collect();

    assert_eq!(paged, names);

    let found: BrowsePage = client.get("/v1/browse?path=projects&q=SITE").await.json();

    assert_eq!(found.entries.len(), 1);

    let cases = [
        ("/v1/browse?path=escape", "path_outside_home"),
        ("/v1/browse?path=projects/missing", "path_not_found"),
        ("/v1/browse?path=projects/notes.md", "path_not_found"),
        ("/v1/browse?path=..", "invalid"),
        ("/v1/browse?path=/etc", "invalid"),
        ("/v1/browse?path=projects/.secret", "invalid"),
        ("/v1/browse?limit=501", "invalid"),
        ("/v1/browse?cursor=xyz", "invalid"),
    ];

    for (path, code) in cases {
        assert_eq!(error_code(&client.get(path).await), code, "{path}");
    }

    let root: BrowsePage = client.get("/v1/browse").await.json();

    assert_eq!(root.path, "");
    assert!(root.entries.iter().all(|entry| entry.name != "escape"));
}
