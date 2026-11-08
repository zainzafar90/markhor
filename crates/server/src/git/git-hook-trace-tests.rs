use super::*;

fn start(sid: &str, id: u32, class: &str) -> String {
    format!(r#"{{"event":"child_start","sid":"{sid}","child_id":{id},"child_class":"{class}"}}"#)
}

fn exit(sid: &str, id: u32, code: i32) -> String {
    format!(r#"{{"event":"child_exit","sid":"{sid}","child_id":{id},"code":{code}}}"#)
}

#[test]
fn text_without_trace_lines_is_unknown_and_unchanged() {
    let (text, hook) = split_trace("lint failed\nsecond");

    assert_eq!(hook, HookExit::Unknown);
    assert_eq!(text, "lint failed\nsecond");
}

#[test]
fn a_hook_that_exits_zero_passed_and_the_trace_is_stripped() {
    let raw = format!(
        "{}\n{}\nnothing to commit",
        start("a", 0, "hook"),
        exit("a", 0, 0)
    );
    let (text, hook) = split_trace(&raw);

    assert_eq!(hook, HookExit::Passed);
    assert_eq!(text, "nothing to commit");
}

#[test]
fn a_hook_with_a_nonzero_exit_failed() {
    let raw = format!("{}\n{}", start("a", 0, "hook"), exit("a", 0, 3));

    assert_eq!(split_trace(&raw).1, HookExit::Failed);
}

#[test]
fn a_hook_that_never_reports_an_exit_failed() {
    assert_eq!(split_trace(&start("a", 0, "hook")).1, HookExit::Failed);
}

#[test]
fn other_children_and_nested_git_calls_are_not_hooks() {
    let raw = format!(
        "{}\n{}\n{}",
        start("a", 1, "?"),
        start("a/b", 0, "hook"),
        exit("a/b", 0, 1)
    );

    assert_eq!(split_trace(&raw).1, HookExit::Passed);
}

#[tokio::test]
async fn a_real_commit_blocked_by_its_hook_reports_failed() {
    let repo = tempfile::tempdir().unwrap();

    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "t"],
        &["config", "user.email", "t@t"],
    ] {
        run_git_traced(repo.path(), args, Duration::from_secs(10))
            .await
            .unwrap();
    }

    let hook = repo.path().join(".git/hooks/pre-commit");

    std::fs::write(&hook, "#!/bin/sh\necho lint failed >&2\nexit 3\n").unwrap();
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::write(repo.path().join("a"), "a").unwrap();

    let step = Duration::from_secs(10);

    run_git_traced(repo.path(), &["add", "a"], step)
        .await
        .unwrap();

    let (output, exit) = run_git_traced(repo.path(), &["commit", "-q", "-m", "x"], step)
        .await
        .unwrap();

    assert!(!output.success);
    assert_eq!(exit, HookExit::Failed);
    assert_eq!(output.stderr, "lint failed");
}
