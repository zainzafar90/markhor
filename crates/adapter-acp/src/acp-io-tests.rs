use std::process::Stdio;
use std::time::Duration;

use serde_json::json;
use tokio::process::Command;

use super::{Conn, Recv};

#[tokio::test]
async fn a_stalled_writer_cannot_accumulate_unbounded_outgoing_messages() {
    let mut child = Command::new("sleep")
        .arg("60")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut conn = Conn::attach(child.stdin.take().unwrap(), child.stdout.take().unwrap());

    for _ in 0..4096 {
        conn.notify("session/cancel", &json!({ "sessionId": "s" }));
    }

    let received = tokio::time::timeout(Duration::from_secs(1), conn.recv()).await;

    assert!(matches!(received, Ok(Recv::Closed(Some(reason))) if reason.contains("outgoing")));

    child.kill().await.unwrap();
    child.wait().await.unwrap();
}
