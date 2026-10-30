use std::path::Path;
use std::time::{Duration, Instant};

use tokio::process::Child;

use super::{finish, spawn};
use crate::process::group_run::group_command;
use crate::process::stop::group_alive;

async fn watched(program: &Path, args: &[&str]) -> (Child, Child, u32) {
    let mut command = group_command(program);

    command.args(args);

    let (child, watchdog) = spawn(
        &mut command,
        true,
        Instant::now() + Duration::from_secs(5),
        async |_| Ok(()),
    )
    .await
    .unwrap();
    let watchdog = watchdog.unwrap();
    let group = watchdog.id().unwrap();

    (child, watchdog, group)
}

async fn gone(group: u32, within: Duration) -> bool {
    let deadline = Instant::now() + within;

    while group_alive(group as i32).unwrap() {
        if Instant::now() >= deadline {
            return false;
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    true
}

#[tokio::test]
async fn a_watched_command_and_its_children_end_when_the_parent_side_closes() {
    let (mut child, watchdog, group) =
        watched(Path::new("/bin/sh"), &["-c", "sleep 60 & wait"]).await;

    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(watchdog);

    assert!(
        tokio::time::timeout(Duration::from_secs(10), child.wait())
            .await
            .is_ok(),
        "the updater outlived its parent"
    );
    assert!(
        gone(group, Duration::from_secs(8)).await,
        "a child stayed alive"
    );
}

#[tokio::test]
async fn a_parent_that_dies_before_it_releases_the_command_runs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ran");
    let script = format!("touch '{}'", marker.display());
    let mut command = group_command("/bin/sh");
    let (entered, observed) = tokio::sync::oneshot::channel();

    command.args(["-c", &script]);

    let caller = tokio::spawn(async move {
        spawn(
            &mut command,
            true,
            Instant::now() + Duration::from_secs(5),
            async move |group| {
                entered.send(group).unwrap();
                std::future::pending::<Result<(), String>>().await
            },
        )
        .await
    });
    let group = observed.await.unwrap();

    caller.abort();

    assert!(matches!(caller.await, Err(error) if error.is_cancelled()));
    assert!(gone(group, Duration::from_secs(8)).await);
    assert!(!marker.exists(), "the command ran before it was owned");
}

#[tokio::test]
async fn an_unrecordable_update_never_runs_the_command() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ran");
    let script = format!("touch '{}'", marker.display());
    let mut command = group_command("/bin/sh");

    command.args(["-c", &script]);

    let started = spawn(
        &mut command,
        true,
        Instant::now() + Duration::from_secs(5),
        async |_| Err("ownership was not recorded".to_owned()),
    )
    .await;

    assert!(started.is_err());
    assert!(!marker.exists(), "the command ran before it was owned");
}

#[tokio::test]
async fn a_term_before_the_parent_side_closes_cannot_free_a_resistant_child() {
    let (mut child, watchdog, group) = watched(
        Path::new("/bin/sh"),
        &["-c", "(trap '' TERM; sleep 60) & wait"],
    )
    .await;

    tokio::time::sleep(Duration::from_millis(300)).await;
    /* what the boot sweep sends first */
    unsafe { libc::killpg(group as i32, libc::SIGTERM) };
    tokio::time::sleep(Duration::from_millis(300)).await;
    drop(watchdog);
    let _ = tokio::time::timeout(Duration::from_secs(10), child.wait()).await;

    assert!(
        gone(group, Duration::from_secs(10)).await,
        "a TERM-resistant child outlived the watchdog"
    );
}

#[tokio::test]
async fn a_quote_in_a_path_cannot_end_the_word() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("it's");

    std::os::unix::fs::symlink("/bin/sh", &binary).unwrap();

    let (mut child, watchdog, group) = watched(&binary, &["-c", "exit 7"]).await;
    let status = child.wait().await.unwrap();

    finish(&mut child, Some(watchdog), Some(group))
        .await
        .unwrap();
    assert_eq!(status.code(), Some(7));
}
