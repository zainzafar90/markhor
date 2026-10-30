use markhor_adapter_acp::AcpAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnHandle};
use markhor_contract::agent_controls::PermissionMode;
use serde_json::{Value, json};

use crate::fake_acp::FakeAcp;

pub fn permission(kind: &str, options: &[(&str, &str)]) -> Value {
    let options: Vec<Value> = options
        .iter()
        .map(|(id, kind)| json!({ "optionId": id, "name": id, "kind": kind }))
        .collect();

    json!({ "permission": {
        "toolCall": { "toolCallId": "t1", "kind": kind, "title": "Run it",
                      "rawInput": { "command": "rm -rf build" } },
        "options": options,
    } })
}

pub const ALL: [(&str, &str); 4] = [
    ("always", "allow_always"),
    ("once", "allow_once"),
    ("no", "reject_once"),
    ("never", "reject_always"),
];

pub fn start(fake: &FakeAcp, mode: PermissionMode) -> (AcpAdapter, TurnHandle) {
    let adapter = fake.adapter();
    let mut request = fake.request("go");

    request.controls.permission_mode = mode;

    let handle = adapter.start_turn(request).unwrap();

    (adapter, handle)
}

pub async fn until_approval(handle: &mut TurnHandle) -> (String, String) {
    loop {
        match handle.events.recv().await {
            Some(AdapterEvent::ApprovalRequested {
                native_id, summary, ..
            }) => {
                return (native_id, summary);
            }
            Some(AdapterEvent::Ended { .. }) | None => panic!("no approval was requested"),
            Some(_) => {}
        }
    }
}

pub fn agent_answer(fake: &FakeAcp) -> Value {
    fake.received()
        .into_iter()
        .find(|message| message["id"] == 901 && message.get("method").is_none())
        .unwrap()["result"]["outcome"]
        .clone()
}
