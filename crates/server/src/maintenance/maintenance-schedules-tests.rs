use super::*;

fn conn() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE schedule_tasks (task_id TEXT, name TEXT, enabled INTEGER,
            next_due_at INTEGER, paused_reason TEXT);
         INSERT INTO schedule_tasks VALUES ('t2', 'later', 1, 7200, NULL);
         INSERT INTO schedule_tasks VALUES ('t1', 'soon', 1, 3600, NULL);
         INSERT INTO schedule_tasks VALUES ('t3', 'stopped', 0, NULL, 'limit');",
    )
    .unwrap();

    conn
}

#[test]
fn schedules_come_soonest_first_with_off_last() {
    let lines = read_schedules(&conn()).unwrap();
    let ids: Vec<&str> = lines.iter().map(|l| l.id.as_str()).collect();

    assert_eq!(ids, ["t1", "t2", "t3"]);
    assert_eq!(
        lines[0].next_due_utc.as_deref(),
        Some("1970-01-01 01:00:00")
    );
    assert!(!lines[2].enabled);
}

#[test]
fn text_shows_dashes_for_missing_values() {
    let text = schedules_text(&read_schedules(&conn()).unwrap());

    let last: Vec<&str> = text.lines().last().unwrap().split_whitespace().collect();

    assert_eq!(last[2..], ["off", "-", "limit"]);
    assert_eq!(schedules_text(&[]), "no schedules");
}

#[test]
fn a_missing_store_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let args = SchedulesArgs {
        data_dir: Some(dir.path().to_path_buf()),
        json: false,
    };

    assert!(run_schedules(args).unwrap_err().starts_with("no store at"));
}
