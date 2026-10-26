use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zenro_adapter_fake::Barriers;

use crate::support::client::{Client, HttpReply};
use crate::support::flow::WAIT;

/* an every task is due one step after the clock moves */
pub fn every_body(task_id: &str, target: Value, minutes: u32) -> Value {
    json!({
        "task_id": task_id,
        "name": "Check CI",
        "prompt": "check the build",
        "schedule": { "kind": "every", "minutes": minutes },
        "time_zone": "UTC",
        "target": target,
        "enabled": true,
    })
}

pub fn chat_target(conversation: impl std::fmt::Display) -> Value {
    json!({ "kind": "chat", "conversation_id": conversation.to_string() })
}

pub fn new_chat_target(project_id: &str) -> Value {
    json!({
        "kind": "new_chat",
        "project_id": project_id,
        "mode": "in_folder",
        "harness": null,
        "model": null,
        "effort": null,
    })
}

pub async fn create_task(client: &Client, body: &Value) -> HttpReply {
    client.post("/v1/schedule/tasks", body).await
}

pub async fn task(client: &Client, task_id: &str) -> Value {
    let list = client.get("/v1/schedule/tasks").await;

    assert_eq!(list.status, 200, "{}", list.body);

    list.value()["tasks"]
        .as_array()
        .and_then(|tasks| tasks.iter().find(|task| task["task_id"] == task_id))
        .cloned()
        .unwrap_or_else(|| panic!("task {task_id} is not listed"))
}

pub async fn runs(client: &Client, task_id: &str) -> Vec<Value> {
    let reply = client
        .get(&format!("/v1/schedule/tasks/{task_id}/runs"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()["runs"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

pub async fn wait_runs(client: &Client, task_id: &str, count: usize) -> Vec<Value> {
    let deadline = Instant::now() + WAIT;

    loop {
        let found = runs(client, task_id).await;

        if found.len() >= count {
            return found;
        }

        assert!(
            Instant::now() < deadline,
            "{} runs after waiting, wanted {count}",
            found.len()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/* newest run, once it reaches the state */
pub async fn wait_state(client: &Client, task_id: &str, state: &str) -> Value {
    let deadline = Instant::now() + WAIT;

    loop {
        let found = runs(client, task_id).await;

        if let Some(run) = found.first().filter(|run| run["state"] == state) {
            return run.clone();
        }

        assert!(
            Instant::now() < deadline,
            "newest run never reached {state}: {found:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn move_clock(barriers: &Barriers, seconds: i64) {
    barriers.clock().advance(seconds);
}

pub fn now_unix(barriers: &Barriers) -> i64 {
    barriers.clock().now_unix().unwrap()
}

pub fn local_minute(unix: i64) -> String {
    jiff::Timestamp::from_second(unix)
        .unwrap()
        .strftime("%Y-%m-%dT%H:%M")
        .to_string()
}
