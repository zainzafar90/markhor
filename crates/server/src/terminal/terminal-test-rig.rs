use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::terminal::TerminalEnd;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::terminal::pty::Launch;
use crate::terminal::session::{Session, StartArgs, supervise};
use crate::terminal::session_input::InputOutcome;

pub struct Rig {
    pub session: Arc<Session>,
    pub done: JoinHandle<TerminalEnd>,
    pub shutdown: watch::Sender<bool>,
    _dir: tempfile::TempDir,
}

pub fn start_with(idle_limit: Duration) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let launch = Launch {
        shell: PathBuf::from("/bin/sh"),
        args: vec!["-l".into()],
        folder: dir.path().to_path_buf(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        hidden: Vec::new(),
        cols: 80,
        rows: 24,
    };
    let running = Session::start(StartArgs {
        id: TerminalId::new_v7(),
        conversation: ConversationId::new_v7(),
        owner: "test".to_owned(),
        started_at: "2026-10-26T09:00:00.000Z".to_owned(),
        launch,
        idle_limit,
    })
    .unwrap();
    let session = running.session.clone();
    let (shutdown, watcher) = watch::channel(false);
    let done = tokio::spawn(supervise(running, watcher));

    Rig {
        session,
        done,
        shutdown,
        _dir: dir,
    }
}

pub fn start() -> Rig {
    start_with(Duration::from_secs(3600))
}

pub fn kept(session: &Session) -> String {
    String::from_utf8_lossy(&session.shared.snapshot(usize::MAX).data).into_owned()
}

pub async fn output_has(session: &Session, needle: &str) -> String {
    for _ in 0..200 {
        let text = kept(session);

        if text.contains(needle) {
            return text;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("never saw {needle}: {}", kept(session));
}

pub async fn type_line(session: &Session, client: &str, seq: u64, line: &str) -> InputOutcome {
    session
        .input(client, seq, line.as_bytes(), || true)
        .await
        .unwrap()
}
