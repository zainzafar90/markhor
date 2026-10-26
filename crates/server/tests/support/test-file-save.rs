use std::path::Path;

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::support::client::Client;
use crate::support::workspace::{make_repo, new_chat, open_project};

/* one save in a chat folder, so the journal holds file.saved */
pub async fn save_flow(client: &Client, home: &Path) {
    let repo = make_repo(&home.join("saved-site"));
    let project = open_project(client, &repo).await;
    let (chat, _) = new_chat(client, project, "in_folder").await;
    let body = json!({
        "path": "README.md",
        "text": "saved\n",
        "expected_hash": format!("{:x}", Sha256::digest(b"hello\n")),
    });
    let reply = client
        .post(&format!("/v1/conversations/{chat}/file"), &body)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
}
