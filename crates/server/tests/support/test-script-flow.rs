use std::time::{Duration, Instant};

use markhor_contract::ids::{ConversationId, ProjectId, ScriptRunId};
use markhor_contract::project_script::{ScriptRun, ScriptRunList, ScriptRunStatus};
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};

const WAIT: Duration = Duration::from_secs(20);

pub async fn set_scripts(client: &Client, project: ProjectId, scripts: Value) -> HttpReply {
    client
        .post(
            &format!("/v1/projects/{project}/scripts"),
            &json!({ "scripts": scripts }),
        )
        .await
}

pub fn script(name: &str, command: &str, timeout_secs: u32) -> Value {
    json!({ "name": name, "command": command, "timeout_secs": timeout_secs })
}

pub async fn start(
    client: &Client,
    chat: ConversationId,
    run_id: ScriptRunId,
    name: &str,
) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/script-runs"),
            &json!({ "run_id": run_id, "name": name }),
        )
        .await
}

pub async fn runs(client: &Client, chat: ConversationId) -> Vec<ScriptRun> {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/script-runs"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json::<ScriptRunList>().runs
}

/* polls until the named script's latest run ends */
pub async fn ended(client: &Client, chat: ConversationId, name: &str) -> ScriptRun {
    let start = Instant::now();

    loop {
        let latest = runs(client, chat)
            .await
            .into_iter()
            .find(|run| run.name == name);

        if let Some(run) = latest.filter(|run| run.status != ScriptRunStatus::Running) {
            return run;
        }

        assert!(start.elapsed() < WAIT, "{name} never ended");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/* polls until the named script has printed `text` */
pub async fn printed(client: &Client, chat: ConversationId, name: &str, text: &str) {
    let start = Instant::now();

    loop {
        let latest = runs(client, chat)
            .await
            .into_iter()
            .find(|run| run.name == name);

        if latest.is_some_and(|run| run.output.contains(text)) {
            return;
        }

        assert!(start.elapsed() < WAIT, "{name} never printed {text:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
