use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::queue_edit::EditCommand;

use super::*;
use crate::wire::wire_request::Method;
use crate::wire::wire_stub::{Stub, ok};

fn transport(body: String) -> (Transport, std::sync::Arc<std::sync::Mutex<Vec<Request>>>) {
    let stub = Stub::new(move |_, _| ok(&body));
    let seen = std::sync::Arc::clone(&stub.seen);

    (Transport::Stub(stub), seen)
}

#[tokio::test]
async fn the_queue_edit_posts_the_text_to_the_command() {
    let (transport, seen) = transport(format!(
        r#"{{"environment_id":"{}"}}"#,
        uuid::Uuid::now_v7()
    ));
    let id = CommandId::new_v7();
    let body = EditCommand {
        text: "better".to_owned(),
    };

    edit_queued(&transport, id, &body).await.unwrap();

    let sent = seen.lock().unwrap();

    assert_eq!(sent[0].method, Method::Post);
    assert_eq!(sent[0].path, format!("/v1/commands/{id}/edit"));
    assert_eq!(sent[0].body.as_deref(), Some(r#"{"text":"better"}"#));
}

#[tokio::test]
async fn lists_read_the_chat_routes() {
    let (transport, seen) = transport("{}".to_owned());
    let id = ConversationId::new_v7();

    let _ = agent_commands(&transport, id).await;
    let _ = folder_files(&transport, id).await;

    let sent = seen.lock().unwrap();

    assert_eq!(
        sent[0].path,
        format!("/v1/conversations/{id}/agent-commands")
    );
    assert_eq!(sent[1].path, format!("/v1/conversations/{id}/files"));
}
