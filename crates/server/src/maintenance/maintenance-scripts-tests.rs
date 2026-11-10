use super::*;

fn conn() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE project_scripts (project_id TEXT, position INTEGER, name TEXT,
            command TEXT, timeout_secs INTEGER);
         INSERT INTO project_scripts VALUES ('p1', 1, 'test', 'cargo test', 600);
         INSERT INTO project_scripts VALUES ('p1', 0, 'build', 'cargo build', 300);
         INSERT INTO project_scripts VALUES ('p2', 0, 'lint', 'npm run lint', 60);",
    )
    .unwrap();

    conn
}

#[test]
fn scripts_keep_their_saved_order() {
    let names: Vec<String> = read_scripts(&conn(), Some("p1"))
        .unwrap()
        .into_iter()
        .map(|s| s.name)
        .collect();

    assert_eq!(names, ["build", "test"]);
    assert_eq!(read_scripts(&conn(), None).unwrap().len(), 3);
}

#[test]
fn text_lines_up_and_empty_says_so() {
    let text = scripts_text(&read_scripts(&conn(), Some("p2")).unwrap());

    assert_eq!(
        text,
        "PROJECT  NAME  TIMEOUT  COMMAND\np2       lint  60s      npm run lint"
    );
    assert_eq!(scripts_text(&[]), "no scripts");
}

#[test]
fn a_blank_project_is_refused() {
    let args = ScriptsArgs {
        data_dir: None,
        project: Some("  ".to_owned()),
        json: false,
    };

    assert_eq!(
        run_scripts(args).unwrap_err(),
        "--project must not be empty"
    );
}
