use std::path::Path;

use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::project_script::ProjectScript;
use rusqlite::params;

use crate::scripts::store::replace_scripts;
use crate::store::handle::Store;

pub async fn prepared(dir: &Path) -> (Store, ConversationId) {
    let store = Store::open(&dir.join("markhor.sqlite3")).await.unwrap();
    let project = ProjectId::new_v7();
    let chat = ConversationId::new_v7();
    let root = dir.to_string_lossy().into_owned();

    store.write(move |tx| {
        tx.execute(
            "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
             VALUES (?1, 'test', ?2, 'fake', 'now', 'now')",
            params![project.to_string(), root],
        )?;
        tx.execute(
            "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                 native_session_id, last_activity_at, harness, project_id)
             VALUES (?1, 'test', ?2, 'default', 'test', 'now', 'fake', ?3)",
            params![chat.to_string(), root, project.to_string()],
        )?;
        replace_scripts(tx, project, &[ProjectScript {
            name: "test".to_owned(),
            command: "echo launched >> launched.txt".to_owned(),
            timeout_secs: 10,
        }])
    }).await.unwrap();

    (store, chat)
}
