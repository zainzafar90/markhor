use rusqlite::Connection;

use super::*;
use crate::store::open_ddl::create_schema;

fn plan() -> String {
    let mut conn = Connection::open_in_memory().unwrap();
    let tx = conn.transaction().unwrap();

    create_schema(&tx).unwrap();

    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT DISTINCT q.conversation_id FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id WHERE {READY}"
    );
    let mut statement = tx.prepare(&sql).unwrap();
    let rows = statement
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap();

    rows.map(Result::unwrap).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_unknown_steer_lookup_uses_its_index_never_a_scan_of_all_commands() {
    let plan = plan();
    let unknown = plan
        .lines()
        .filter(|line| line.contains("USING INDEX command_states_unknown"))
        .count();

    assert!(unknown >= 1, "{plan}");
    assert!(!plan.lines().any(|line| line.contains("SCAN u")), "{plan}");
}
