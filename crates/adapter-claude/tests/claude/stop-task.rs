use crate::fake_claude::{collect, ended, fast_timeouts};
use crate::steer::{completed, is_tool, stdin_lines, steer, steer_fake, wait_for};

#[tokio::test]
async fn a_stop_names_one_task_and_leaves_the_turn_running() {
    let fake = steer_fake("steer-subagent.jsonl", "take", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_tool).await;
    handle
        .stops
        .as_ref()
        .expect("claude supports per-task stops")
        .send("task_7".to_owned())
        .await
        .unwrap();
    steer(&handle, "go on").await;

    let events = collect(&mut handle).await;
    let lines = stdin_lines(&fake);
    let stop = lines
        .iter()
        .find(|line| line["request"]["subtype"] == "stop_task")
        .expect("the stop reached claude");

    assert_eq!(stop["request"]["task_id"], "task_7");
    assert_eq!(*ended(&events), completed());
}
