use rusqlite::{Connection, params};
use zenro_contract::ids::{ConversationId, ProjectId};

use super::{KEEP_TURNS, drop_old_turns, drop_oldest, trees_to_keep};
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;

fn database() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY, project_id TEXT);",
    )
    .unwrap();
    conn.execute_batch(CHECKPOINTS_DDL).unwrap();

    conn
}

fn add_turns(conn: &Connection, chat: ConversationId, project: ProjectId, turns: usize) {
    conn.execute(
        "INSERT OR IGNORE INTO conversations VALUES (?1, ?2)",
        params![chat.to_string(), project.to_string()],
    )
    .unwrap();

    for turn in 0..turns {
        for kind in ["start", "end"] {
            conn.execute(
                "INSERT INTO checkpoints (conversation_id, run_id, kind, status, tree_id, captured_at)
                 VALUES (?1, ?2, ?3, 'ready', ?4, 'now')",
                params![
                    chat.to_string(),
                    format!("{chat}-{turn}"),
                    kind,
                    format!("{turn:040}")
                ],
            )
            .unwrap();
        }
    }
}

fn dropped(conn: &Connection, chat: ConversationId) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM checkpoints WHERE conversation_id = ?1 AND status = 'dropped'",
        [chat.to_string()],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn the_oldest_turns_past_the_cap_are_dropped_first_and_other_chats_are_untouched() {
    let conn = database();
    let (busy, quiet, project) = (
        ConversationId::new_v7(),
        ConversationId::new_v7(),
        ProjectId::new_v7(),
    );

    add_turns(&conn, busy, project, KEEP_TURNS + 5);
    add_turns(&conn, quiet, project, 3);

    assert_eq!(drop_old_turns(&conn, busy, KEEP_TURNS).unwrap(), 10);
    assert_eq!(
        dropped(&conn, busy),
        10,
        "both ends of the five oldest turns"
    );
    assert_eq!(dropped(&conn, quiet), 0);

    let oldest_kept: String = conn
        .query_row(
            "SELECT run_id FROM checkpoints WHERE conversation_id = ?1 AND status <> 'dropped'
             ORDER BY checkpoint_id LIMIT 1",
            [busy.to_string()],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(oldest_kept, format!("{busy}-5"));
    assert_eq!(
        drop_old_turns(&conn, busy, KEEP_TURNS).unwrap(),
        0,
        "a second pass changes nothing"
    );
}

#[test]
fn the_size_cap_drops_the_oldest_turns_of_the_whole_project() {
    let conn = database();
    let (first, second, project) = (
        ConversationId::new_v7(),
        ConversationId::new_v7(),
        ProjectId::new_v7(),
    );

    add_turns(&conn, first, project, 4);
    add_turns(&conn, second, project, 4);

    assert_eq!(
        drop_oldest(&conn, project, 3).unwrap(),
        6,
        "three turns, both ends"
    );
    assert_eq!(dropped(&conn, first), 6, "the first chat's turns are older");
    assert_eq!(dropped(&conn, second), 0);
    assert_eq!(trees_to_keep(&conn, project).unwrap().len(), 4);
}
