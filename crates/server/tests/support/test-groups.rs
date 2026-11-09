use markhor_contract::ids::{CommandId, ConversationId, GroupId, ProjectId};
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};

pub struct Target {
    pub chat: ConversationId,
    pub command: CommandId,
    pub harness: &'static str,
    pub mode: Option<&'static str>,
    pub acp_agent: Option<&'static str>,
}

impl Target {
    pub fn new(harness: &'static str) -> Self {
        Self {
            chat: ConversationId::new_v7(),
            command: CommandId::new_v7(),
            harness,
            mode: None,
            acp_agent: None,
        }
    }

    pub fn acp(agent: &'static str) -> Self {
        Self {
            acp_agent: Some(agent),
            ..Self::new("acp")
        }
    }

    pub fn ask(mut self) -> Self {
        self.mode = Some("ask");
        self
    }

    pub fn adopting(mut self, chat: ConversationId) -> Self {
        self.chat = chat;
        self
    }

    fn json(&self) -> Value {
        json!({
            "conversation_id": self.chat,
            "command_id": self.command,
            "harness": self.harness,
            "acp_agent": self.acp_agent,
            "model": null,
            "effort": null,
            "permission_mode": self.mode,
        })
    }
}

pub fn body(
    group: GroupId,
    project: Option<ProjectId>,
    placement: &str,
    targets: &[Target],
) -> Value {
    json!({
        "group_id": group,
        "text": "Fix the flaky login test",
        "project_id": project,
        "placement": placement,
        "targets": targets.iter().map(Target::json).collect::<Vec<_>>(),
    })
}

pub async fn post_group(client: &Client, body: &Value) -> HttpReply {
    client.post("/v1/chat-groups", body).await
}

pub async fn groups(client: &Client) -> Value {
    let reply = client.get("/v1/chat-groups").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub fn states(reply: &HttpReply) -> Vec<String> {
    reply.value()["group"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| member["state"].as_str().unwrap().to_owned())
        .collect()
}

pub async fn chat_count(client: &Client) -> usize {
    let reply = client.get("/v1/conversations").await;

    reply.value()["conversations"].as_array().unwrap().len()
}
