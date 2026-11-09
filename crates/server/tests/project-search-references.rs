#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::project_search::{found, paths, start};
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn the_refs_scope_searches_reference_folders_and_names_their_root() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let home = home(&server);
    let repo = make_repo(&home.join("site"));
    let notes = home.join("notes");

    std::fs::create_dir_all(&notes).unwrap();
    std::fs::write(repo.join("own.txt"), "needle own\n").unwrap();
    std::fs::write(notes.join("note.md"), "needle in notes\n").unwrap();

    let project = open_project(&client, &repo).await;
    let update = json!({ "references": [{ "path": notes.to_str().unwrap() }] });
    let updated = client
        .post(&format!("/v1/projects/{project}/update"), &update)
        .await;

    assert_eq!(updated.status, 200, "{}", updated.body);

    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let own = found(&client, chat, "q=needle").await;
    let refs = found(&client, chat, "q=needle&refs=true").await;

    assert_eq!(paths(&own), ["own.txt"]);
    assert_eq!(own.files[0].root_id, None);
    assert_eq!(paths(&refs), ["note.md"]);
    assert_eq!(refs.files[0].root_id.as_deref(), notes.to_str());
}
