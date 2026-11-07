#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::live::{run_turn, start, temp_repo, tool_calls, tool_inputs};

/* runs a real agent; spends tokens */
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn codex_plan_mode_yields_a_plan_card() {
    let dir = tempfile::tempdir().unwrap();
    let (server, client) = start(dir.path(), Harness::Codex).await;
    let id = ConversationId::new_v7();
    let cwd = temp_repo(dir.path());
    let notes = std::path::Path::new(&cwd).join("notes.txt");

    std::fs::write(&notes, "first line\n").unwrap();

    let body = json!({ "conversation_id": id, "harness": Harness::Codex, "cwd": cwd });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let path = format!("/v1/conversations/{id}/settings");
    let on = json!({ "plan": "on" });

    assert_eq!(client.post(&path, &on).await.status, 200);

    let ask = "Plan how to add a second line to notes.txt. Do not edit files. The line text is `second line`; do not ask questions.";
    let blocks = run_turn(&client, id, ask).await;
    let plans = tool_inputs(&blocks, "ExitPlanMode");

    println!("plan tools: {plans:?}");
    assert!(
        plans.iter().any(|p| p.len() > 20),
        "no plan card: {plans:?}"
    );
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "first line\n");

    assert_eq!(
        client.post(&path, &json!({ "plan": "off" })).await.status,
        200
    );

    let blocks = run_turn(&client, id, "Implement the plan.").await;

    println!("implement tools: {:?}", tool_calls(&blocks));
    println!("implement file: {:?}", std::fs::read_to_string(&notes));
    assert_eq!(tool_inputs(&blocks, "ExitPlanMode").len(), plans.len());
    assert!(std::fs::read_to_string(&notes).unwrap().lines().count() >= 2);
    server.shutdown().await;
}
