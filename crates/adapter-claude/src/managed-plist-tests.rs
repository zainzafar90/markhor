use super::*;

fn script(dir: &tempfile::TempDir, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.path().join("fake-plutil");

    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

    path
}

/* load must not turn a result into Timeout */
const PATIENT: Duration = Duration::from_secs(120);

fn run(body: &str) -> Result<String, PlistError> {
    let dir = tempfile::TempDir::new().unwrap();

    plist_json(&script(&dir, body), Path::new("/x.plist"), PATIENT)
}

#[test]
fn converted_json_comes_back_whole() {
    assert_eq!(
        run(r#"echo '{"model":"opus"}'"#).unwrap(),
        "{\"model\":\"opus\"}\n"
    );
}

#[test]
fn the_tool_gets_fixed_argv_and_no_stdin() {
    let args = run(r#"echo "$@"; cat"#).unwrap();

    assert_eq!(args, "-convert json -o - /x.plist\n");
}

#[test]
fn a_failing_tool_is_an_exit_error() {
    assert_eq!(run("exit 3"), Err(PlistError::Exit(Some(3))));
}

#[test]
fn a_missing_tool_is_a_spawn_error() {
    let error = plist_json(
        Path::new("/nonexistent/plutil"),
        Path::new("/x.plist"),
        PATIENT,
    );

    assert_eq!(error, Err(PlistError::Spawn(std::io::ErrorKind::NotFound)));
}

#[test]
fn oversized_output_is_refused() {
    assert_eq!(run("yes | head -c 2000000"), Err(PlistError::TooLarge));
}

#[test]
fn non_utf8_output_is_refused() {
    assert_eq!(run(r"printf '\377'"), Err(PlistError::NotUtf8));
}

#[test]
fn a_hung_tool_is_killed_at_the_limit() {
    let dir = tempfile::TempDir::new().unwrap();
    let mut child = Command::new(script(&dir, "sleep 30"))
        .stdout(Stdio::null())
        .spawn()
        .unwrap();

    assert_eq!(
        wait_within(&mut child, Duration::from_millis(50)).unwrap_err(),
        PlistError::Timeout
    );
}

#[test]
fn a_missing_plist_is_none_without_running_anything() {
    assert_eq!(plist_text(Path::new("/nonexistent/x.plist")), None);
}

#[test]
fn only_plist_files_take_the_converter() {
    assert!(is_plist(Path::new(PLIST_PATH)));
    assert!(!is_plist(Path::new("/a/managed-settings.json")));
}
