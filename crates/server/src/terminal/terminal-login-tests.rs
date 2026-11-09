use std::ffi::OsString;

use markhor_contract::ids::TerminalId;
use tokio::sync::watch;

use super::*;
use crate::terminal::config::TerminalConfig;
use crate::terminal::test_rig::output_has;

async fn open(cols: u16, rows: u16) -> (Result<Opened, OpError>, Terminals, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let (stop, shutdown) = watch::channel(false);
    let config = TerminalConfig {
        shell: "/bin/sh".into(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        public_bind: false,
    };
    let terminals = Terminals::new(store.clone(), shutdown, config);
    let body = OpenTerminal {
        terminal_id: TerminalId::new_v7(),
        cols,
        rows,
    };
    let opened = open_login_terminal(&terminals, &store, dir.path(), ("test", body)).await;

    std::mem::forget(stop);

    (opened, terminals, dir)
}

#[tokio::test]
async fn a_login_shell_opens_with_no_chat_and_runs_the_typed_command() {
    let (opened, terminals, dir) = open(80, 24).await;
    let opened = opened.unwrap();

    assert_eq!(opened.info.conversation_id, sign_in_chat());
    assert!(dir.path().join("cli-sign-in").is_dir());

    let session = terminals.get(opened.info.terminal_id).unwrap();

    session
        .input("c", 0, b"echo LOGIN-$((20+22))\n", || true)
        .await
        .unwrap();
    output_has(&session, "LOGIN-42").await;
}

#[tokio::test]
async fn a_screen_size_outside_the_limits_opens_nothing() {
    let (opened, terminals, _dir) = open(80, 0).await;

    assert!(opened.is_err());
    assert!(terminals.list(sign_in_chat()).await.is_empty());
}
