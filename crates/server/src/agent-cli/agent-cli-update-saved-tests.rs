use super::*;
use crate::store::schema_agent_updates::AGENT_UPDATES_DDL;

fn view(outcome: UpdateOutcome, line: &str) -> AgentUpdateView {
    AgentUpdateView {
        outcome,
        from_version: Some("1.0.0".to_owned()),
        to_version: None,
        exit_code: Some(1),
        last_line: Some(line.to_owned()),
        output: "dropped".to_owned(),
        started_at: "t0".to_owned(),
        ended_at: Some("t1".to_owned()),
    }
}

fn database() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(AGENT_UPDATES_DDL).unwrap();

    conn
}

#[test]
fn the_newest_update_replaces_the_old_one_and_its_message_is_bounded() {
    let conn = database();
    let long = "x".repeat(MAX_MESSAGE_CHARS * 2);

    save_update(
        &conn,
        Harness::Codex,
        "npm",
        &view(UpdateOutcome::Updated, "old"),
    )
    .unwrap();
    save_update(
        &conn,
        Harness::Codex,
        "npm",
        &view(UpdateOutcome::Failed, &long),
    )
    .unwrap();

    let kept = load_update(&conn, Harness::Codex).unwrap().unwrap();

    assert_eq!(kept.outcome, UpdateOutcome::Failed);
    assert_eq!(kept.last_line.unwrap().chars().count(), MAX_MESSAGE_CHARS);
    assert_eq!(kept.output, "");
    assert_eq!(load_update(&conn, Harness::Claude).unwrap(), None);
}

#[test]
fn a_running_update_is_not_saved() {
    let conn = database();
    let mut running = view(UpdateOutcome::Running, "");

    running.ended_at = None;
    save_update(&conn, Harness::Codex, "npm", &running).unwrap();

    assert_eq!(load_update(&conn, Harness::Codex).unwrap(), None);
}
