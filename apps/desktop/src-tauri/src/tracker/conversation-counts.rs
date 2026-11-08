use markhor_contract::ids::ConversationId;
use serde::Deserialize;
use serde::de::IgnoredAny;

/* only count fields, so newer enum values never fail the parse */
#[derive(Debug, Deserialize)]
pub struct ConversationList {
    conversations: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    conversation_id: ConversationId,
    title: String,
    status: String,
    attention: Option<IgnoredAny>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub conversation_id: ConversationId,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub running: usize,
    pub waiting: Vec<Waiting>,
}

/* GET /v1/conversations; attention set means needs you */
pub fn counts(list: &ConversationList) -> Counts {
    let running = list
        .conversations
        .iter()
        .filter(|conversation| conversation.status == "running")
        .count();
    let waiting = list
        .conversations
        .iter()
        .filter(|conversation| conversation.attention.is_some())
        .map(|conversation| Waiting {
            conversation_id: conversation.conversation_id,
            title: conversation.title.clone(),
        })
        .collect();

    Counts { running, waiting }
}

/* only newly waiting chats earn a notification */
pub fn newly_waiting<'a>(before: &Counts, after: &'a Counts) -> Vec<&'a Waiting> {
    after
        .waiting
        .iter()
        .filter(|item| {
            !before
                .waiting
                .iter()
                .any(|known| known.conversation_id == item.conversation_id)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn conversation(id: &str, status: &str, attention: Value) -> Value {
        json!({
            "conversation_id": id,
            "title": "A chat",
            "status": status,
            "last_activity_at": "2026-01-01T00:00:00Z",
            "queue_paused_reason": null,
            "harness": "claude",
            "default_model": "default",
            "settings_revision": 0,
            "permission_mode": "ask",
            "plan": "off",
            "effort": "default",
            "attention": attention,
            "project_id": null,
            "worktree_id": null,
            "archived": false,
            "output_seq": 0,
            "marks": {"seen_seq": 0, "pinned": false, "snooze": null},
        })
    }

    fn list(conversations: Vec<Value>) -> Result<ConversationList, serde_json::Error> {
        serde_json::from_value(json!({
            "environment_id": "01a172d9-dc64-743a-a601-c37457ba2e8d",
            "conversations": conversations,
        }))
    }

    #[test]
    fn counts_running_and_waiting_chats() {
        let waiting_id = "01a172d9-dc64-743a-a601-c37457ba2e8b";
        let parsed = list(vec![
            conversation(
                "01a172d9-dc64-743a-a601-c37457ba2e8a",
                "running",
                Value::Null,
            ),
            conversation(waiting_id, "needs_attention", json!("approval")),
            conversation("01a172d9-dc64-743a-a601-c37457ba2e8c", "idle", Value::Null),
        ]);
        let counts = counts(&parsed.expect("a valid list"));

        assert_eq!(counts.running, 1);
        assert_eq!(counts.waiting.len(), 1);
        assert_eq!(counts.waiting[0].conversation_id.to_string(), waiting_id);
    }

    #[test]
    fn newer_enum_values_still_count() {
        let mut newer = conversation("01a172d9-dc64-743a-a601-c37457ba2e8a", "later", json!("x"));

        newer["chat_move"] = json!({"direction": "sideways", "stage": "later"});

        let counts = counts(&list(vec![newer]).expect("unknown enums parse"));

        assert_eq!(counts.waiting.len(), 1);
    }

    #[test]
    fn a_waiting_chat_without_a_valid_id_is_an_error_not_blank() {
        let mut missing = conversation("x", "idle", json!("approval"));

        if let Some(fields) = missing.as_object_mut() {
            fields.remove("conversation_id");
        }

        assert!(list(vec![missing]).is_err());
        assert!(list(vec![conversation("", "idle", json!("approval"))]).is_err());
        assert!(
            serde_json::from_value::<ConversationList>(json!({"error": "unauthorized"})).is_err()
        );
    }

    #[test]
    fn only_new_waiting_chats_notify() {
        let one = Waiting {
            conversation_id: ConversationId::new_v7(),
            title: "A".to_owned(),
        };
        let two = Waiting {
            conversation_id: ConversationId::new_v7(),
            title: "B".to_owned(),
        };
        let before = Counts {
            running: 0,
            waiting: vec![one.clone()],
        };
        let after = Counts {
            running: 0,
            waiting: vec![one, two.clone()],
        };

        assert_eq!(newly_waiting(&before, &after), vec![&two]);
    }
}
