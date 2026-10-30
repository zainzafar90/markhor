use markhor_contract::ids::TransferId;
use markhor_contract::transfer::TransferState;
use rusqlite::Connection;

use super::{begin_release, set_transfer_state};
use crate::store::schema_transfer::TRANSFER_DDL;

fn database(id: TransferId) -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch("CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY);")
        .unwrap();
    conn.execute_batch(TRANSFER_DDL).unwrap();
    conn.execute(
        "INSERT INTO transfers (transfer_id, conversation_id, target_conversation_id, source,
             target, state, created_at, updated_at)
         VALUES (?1, 'c', 't', '{}', '{}', 'preflight', 'now', 'now')",
        [id.to_string()],
    )
    .unwrap();

    conn
}

fn releasing(conn: &Connection, id: TransferId) -> bool {
    conn.query_row(
        "SELECT releasing FROM transfers WHERE transfer_id = ?1",
        [id.to_string()],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn progress_recorded_after_a_cancel_keeps_the_cancel() {
    let id = TransferId::new_v7();
    let conn = database(id);

    begin_release(&conn, id, "the move was cancelled").unwrap();

    for state in [TransferState::Locked, TransferState::Copied] {
        set_transfer_state(&conn, id, state, None).unwrap();

        assert!(releasing(&conn, id), "{state:?} erased the cancel");
    }
}
