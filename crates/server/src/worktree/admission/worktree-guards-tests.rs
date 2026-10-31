use std::path::Path;

use markhor_contract::ids::{ConversationId, ProjectId};
use rusqlite::{Connection, params};

use super::{scripts_within, terminal_within};

fn database() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE conversations (conversation_id TEXT, cwd TEXT, project_id TEXT);
         CREATE TABLE script_runs (conversation_id TEXT, status TEXT);",
    )
    .unwrap();

    conn
}

#[test]
fn running_scripts_in_nested_folders_block_the_worktree() {
    let conn = database();

    conn.execute(
        "INSERT INTO conversations VALUES ('chat', '/repo/worktree/sub', 'project')",
        [],
    )
    .unwrap();
    conn.execute("INSERT INTO script_runs VALUES ('chat', 'running')", [])
        .unwrap();

    assert!(scripts_within(&conn, Path::new("/repo/worktree")).unwrap());
    assert!(!scripts_within(&conn, Path::new("/repo/worktree-two")).unwrap());

    conn.execute("UPDATE script_runs SET status = 'succeeded'", [])
        .unwrap();

    assert!(!scripts_within(&conn, Path::new("/repo/worktree")).unwrap());
}

#[test]
fn unknown_shell_cwd_blocks_any_worktree_of_its_project() {
    let conn = database();
    let chat = ConversationId::new_v7();
    let project = ProjectId::new_v7();

    conn.execute(
        "INSERT INTO conversations VALUES (?1, '/repo', ?2)",
        params![chat.to_string(), project.to_string()],
    )
    .unwrap();

    assert!(terminal_within(&conn, &[chat], Path::new("/elsewhere/worktree"), project).unwrap());
    assert!(
        !terminal_within(
            &conn,
            &[chat],
            Path::new("/elsewhere/worktree"),
            ProjectId::new_v7()
        )
        .unwrap()
    );
}
