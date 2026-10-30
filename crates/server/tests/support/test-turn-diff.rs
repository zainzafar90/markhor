use markhor_contract::ids::RunId;
use serde_json::Value;

use crate::support::checkpoint::Rig;
use crate::support::client::HttpReply;
use crate::support::recovery::database;

pub async fn turns(rig: &Rig) -> Vec<Value> {
    let reply = rig
        .client
        .get(&format!("/v1/conversations/{}/turn-diffs", rig.chat))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()["turns"].as_array().unwrap().clone()
}

/* `to` is end, now, or a run id */
pub async fn turn_diff(rig: &Rig, run: RunId, to: &str) -> HttpReply {
    let path = format!("/v1/conversations/{}/turn-diffs/{run}?to={to}", rig.chat);

    rig.client.get(&path).await
}

/* one file's patch for the same scope; `tree` pins a now diff */
pub async fn patch(rig: &Rig, run: RunId, to: &str, query: &str) -> HttpReply {
    let path = format!(
        "/v1/conversations/{}/turn-diffs/{run}/patch?to={to}&{query}",
        rig.chat
    );

    rig.client.get(&path).await
}

pub async fn patch_of(rig: &Rig, run: RunId, to: &str, file_path: &str) -> Value {
    let reply = patch(rig, run, to, &format!("path={file_path}")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()["patch"].clone()
}

pub async fn diff_ok(rig: &Rig, run: RunId, to: &str) -> Value {
    let reply = turn_diff(rig, run, to).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub fn file<'a>(diff: &'a Value, path: &str) -> &'a Value {
    diff["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path)
        .unwrap_or_else(|| panic!("{path} missing from {diff}"))
}

pub fn paths(diff: &Value) -> Vec<String> {
    diff["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap().to_owned())
        .collect()
}

pub fn update(dir: &std::path::Path, sql: &str, run: RunId) {
    database(dir).execute(sql, [run.to_string()]).unwrap();
}
