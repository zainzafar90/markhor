use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use super::ask;
use crate::refresh_lock::RefreshLock;

enum Handshake {
    Answered,
    Silent,
}

async fn probe_keeps_pipes_open(handshake: Handshake) {
    let answer = matches!(handshake, Handshake::Answered);
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("refresh-probe.sh");

    std::fs::write(&binary, include_str!("refresh-probe-fixture.sh")).unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();

    if !answer {
        std::fs::write(root.path().join("no-answer"), "").unwrap();
    }

    /* hang guard only; silent case sleeps 5s */
    let result = tokio::time::timeout(
        Duration::from_secs(40),
        ask(
            binary,
            root.path().to_owned(),
            RefreshLock::in_config(Some(root.path())),
            crate::command_list::parse_answer,
        ),
    )
    .await
    .unwrap();
    let observed = std::fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();

    assert_eq!(result.is_ok(), answer, "{result:?}; {observed:?}");
    assert!(root.path().join("refresh-settled").exists(), "{observed:?}");
    assert!(
        !root.path().join("early-eof").exists(),
        "probe closed stdin before refresh settled"
    );
}

#[tokio::test]
async fn handshake_answer_keeps_pipes_open_during_refresh() {
    probe_keeps_pipes_open(Handshake::Answered).await;
}

#[tokio::test]
async fn handshake_timeout_keeps_pipes_open_during_refresh() {
    probe_keeps_pipes_open(Handshake::Silent).await;
}
