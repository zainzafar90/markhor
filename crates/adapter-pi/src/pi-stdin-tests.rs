use std::process::Stdio;

use markhor_contract::agent_input_limits::{InputOverload, MAX_QUEUED_BYTES};
use tokio::process::Command;
use tokio::task::JoinSet;

use super::spawn_writer;

#[tokio::test]
async fn a_stalled_agent_refuses_steers_but_keeps_control_replies() {
    let mut child = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn sleep");
    let stdin = child.stdin.take().expect("piped stdin");
    let mut tasks = JoinSet::new();
    let mut link = spawn_writer(stdin, &mut tasks);
    let chunk = MAX_QUEUED_BYTES / 4 + 1;

    assert_eq!(link.room_for(chunk), Ok(()));

    for _ in 0..5 {
        link.send("x".repeat(chunk));
    }

    assert!(matches!(link.room_for(1), Err(InputOverload::Bytes { .. })));

    link.send("control reply".to_owned());

    let moved = link.take();

    assert!(matches!(
        moved.room_for(1),
        Err(InputOverload::Bytes { .. })
    ));
}
