use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::agent_process::Agent;
use crate::group::ProcessGroup;
use crate::held_child::HeldChild;
use crate::refresh_lock::RefreshLock;
use crate::timeouts::Timeouts;

#[tokio::test]
async fn retirement_keeps_stdin_open_until_refresh_settles() {
    let root = tempfile::tempdir().unwrap();
    let lock = root.path().join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();

    let child = Command::new("/bin/sh")
        .args(["-c", include_str!("retirement-refresh-fixture.sh")])
        .current_dir(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let group = ProcessGroup::from_leader(child.id().unwrap())
        .unwrap()
        .with_refresh(RefreshLock::in_config(Some(root.path())));
    let timeouts = Timeouts::default();
    let mut process = Agent::Cold {
        child: Box::new(HeldChild::new(child, RefreshLock::default())),
        group,
        guard: Box::default(),
    }
    .open(&timeouts)
    .await
    .unwrap();

    assert_eq!(
        process.stdout.next_line().await.unwrap().as_deref(),
        Some("ready")
    );

    let observe = async {
        tokio::time::sleep(Duration::from_millis(200)).await;

        let early = root.path().join("early-eof").exists();

        std::fs::remove_dir(lock).unwrap();

        early
    };
    let ((), early) = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(super::retire(process, &timeouts), observe)
    })
    .await
    .unwrap();

    assert!(!early, "retirement closed stdin during refresh");
}
