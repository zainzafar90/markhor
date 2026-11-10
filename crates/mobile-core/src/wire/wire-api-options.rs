use markhor_contract::agent_options::AgentOptionsChange;
use markhor_contract::chat_settings::ChatSettingsReply;
use markhor_contract::ids::ConversationId;

use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, post_json};

pub async fn change_agent_options(
    transport: &Transport,
    id: ConversationId,
    body: &AgentOptionsChange,
) -> ApiResult<ChatSettingsReply> {
    post_json(transport, chat_path(id, "agent-options"), body).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::wire_request::Method;
    use crate::wire::wire_stub::{Stub, ok};

    #[tokio::test]
    async fn the_change_posts_only_the_set_fields_to_the_route() {
        let stub = Stub::new(|_, _| ok("{}"));
        let seen = std::sync::Arc::clone(&stub.seen);
        let transport = Transport::Stub(stub);
        let id = ConversationId::new_v7();
        let body = AgentOptionsChange {
            fast_mode: Some(true),
            thinking: None,
            expected_settings_revision: Some(3),
        };

        let _ = change_agent_options(&transport, id, &body).await;

        let sent = seen.lock().unwrap();

        assert_eq!(sent[0].method, Method::Post);
        assert_eq!(
            sent[0].path,
            format!("/v1/conversations/{id}/agent-options")
        );
        assert_eq!(
            sent[0].body.as_deref(),
            Some(r#"{"fast_mode":true,"thinking":null,"expected_settings_revision":3}"#)
        );
    }
}
