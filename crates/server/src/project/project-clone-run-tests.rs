use super::*;

#[test]
fn reads_git_progress_lines() {
    let received = parse_progress("Receiving objects:  42% (123/456), 1.2 MiB | 3 MiB/s");

    assert_eq!(received, Some(("Receiving objects".to_owned(), 42)));
    assert_eq!(
        parse_progress("Resolving deltas: 100% (3/3), done."),
        Some(("Resolving deltas".to_owned(), 100))
    );
    assert_eq!(
        parse_progress("remote: Counting objects:   7% (1/14)"),
        Some(("Counting objects".to_owned(), 7))
    );
}

#[test]
fn ignores_odd_input() {
    for line in [
        "",
        "   ",
        "Cloning into 'repo'...",
        "fatal: repository not found",
        "remote: Enumerating objects: 5, done.",
        "Receiving objects: 101% (1/1)",
        "Receiving objects: 99999% (1/1)",
        "Receiving objects: -5% (1/1)",
        "Receiving objects: % (1/1)",
        "Receiving objects: 4 2%",
        ": 50%",
        "100% done",
        "Bad\u{0}phase: 50%",
        "A very very very very very long phase name here: 5%",
    ] {
        assert_eq!(parse_progress(line), None, "{line:?}");
    }
}

#[test]
fn splits_on_carriage_returns_and_keeps_the_partial_tail() {
    let mut buffer = b"Receiving objects:  1%\rReceiving objects:  2%\rdone\nrest".to_vec();
    let lines = drain_lines(&mut buffer);

    assert_eq!(
        lines,
        ["Receiving objects:  1%", "Receiving objects:  2%", "done"]
    );
    assert_eq!(buffer, b"rest");
}

#[test]
fn keeps_only_the_last_bytes_of_error_text() {
    let mut kept = String::new();

    for _ in 0..2000 {
        keep_tail(&mut kept, "é-line");
    }

    assert!(kept.len() <= KEPT_ERROR_BYTES);
    assert!(kept.ends_with("é-line\n"));
}

async fn store_in(dir: &std::path::Path) -> Store {
    Store::open(&dir.join("markhor.db")).await.expect("store")
}

#[tokio::test]
async fn a_failed_clone_reports_git_stderr_and_a_good_one_succeeds() {
    let held = tempfile::tempdir().expect("temp dir");
    let dir = std::fs::canonicalize(held.path()).expect("dir");
    let store = store_in(&dir).await;
    let id = ProjectId(uuid::Uuid::nil());
    let missing = dir.join("nope");
    let bad = clone_with_progress(
        &store,
        id,
        &dir,
        &[
            "clone",
            "--progress",
            "--",
            missing.to_str().expect("utf8"),
            "out",
        ],
    )
    .await;

    assert!(matches!(bad, Err(ToolError::Failed(text)) if text.contains("git clone failed")));

    let origin = dir.join("origin");
    std::fs::create_dir(&origin).expect("origin");

    let init = command(Tool::Git, &origin, &["init", "-q"]).status().await;

    assert!(init.expect("git init").success());

    let good = clone_with_progress(
        &store,
        id,
        &dir,
        &[
            "clone",
            "--progress",
            "--",
            origin.to_str().expect("utf8"),
            "copy",
        ],
    )
    .await;

    assert!(good.is_ok(), "{good:?}");
}

#[tokio::test]
async fn a_chatty_stdout_does_not_stall_the_clone() {
    let held = tempfile::tempdir().expect("temp dir");
    let dir = std::fs::canonicalize(held.path()).expect("dir");
    let store = store_in(&dir).await;
    let mut fake = crate::process::group_run::group_command("sh");

    fake.args([
        "-c",
        "head -c 300000 /dev/zero; echo 'Receiving objects: 5% (1/2)' >&2",
    ])
    .current_dir(&dir)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    let run = run_clone(&store, ProjectId(uuid::Uuid::nil()), &dir, fake);
    let done = tokio::time::timeout(std::time::Duration::from_secs(20), run).await;

    assert!(matches!(done, Ok(Ok(()))), "{done:?}");
}

#[test]
fn clone_ssh_never_waits_for_a_prompt() {
    let built = clone_command(std::path::Path::new("."), &["clone"]);
    let env: Vec<_> = built.as_std().get_envs().collect();
    let pair = |name: &'static str, value: &'static str| {
        (
            std::ffi::OsStr::new(name),
            Some(std::ffi::OsStr::new(value)),
        )
    };

    assert!(env.contains(&pair("GIT_TERMINAL_PROMPT", "0")));

    if std::env::var_os("GIT_SSH_COMMAND").is_none() && std::env::var_os("GIT_SSH").is_none() {
        assert!(env.contains(&pair("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")));
    }
}
