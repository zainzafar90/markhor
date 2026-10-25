use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waiting {
    pub conversation_id: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub running: usize,
    pub waiting: Vec<Waiting>,
}

/* GET /v1/conversations; attention set means needs you */
pub fn counts(list: &Value) -> Result<Counts, String> {
    let conversations = list
        .get("conversations")
        .and_then(Value::as_array)
        .ok_or("conversation list has no conversations array")?;
    let mut counts = Counts::default();

    for conversation in conversations {
        let text = |key: &str| conversation.get(key).and_then(Value::as_str);

        if text("status") == Some("running") {
            counts.running += 1;
        }

        if conversation
            .get("attention")
            .is_some_and(|value| !value.is_null())
        {
            counts.waiting.push(Waiting {
                conversation_id: text("conversation_id").unwrap_or_default().to_owned(),
                title: text("title").unwrap_or_default().to_owned(),
            });
        }
    }

    Ok(counts)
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
    use serde_json::json;

    use super::*;

    #[test]
    fn counts_running_and_waiting_chats() {
        let list = json!({"conversations": [
            {"conversation_id": "a", "title": "A", "status": "running", "attention": null},
            {"conversation_id": "b", "title": "B", "status": "needs_attention", "attention": "approval"},
            {"conversation_id": "c", "title": "C", "status": "idle", "attention": null},
        ]});
        let counts = counts(&list).unwrap_or_default();

        assert_eq!(counts.running, 1);
        assert_eq!(counts.waiting.len(), 1);
        assert_eq!(counts.waiting[0].conversation_id, "b");
    }

    #[test]
    fn a_broken_list_is_an_error_not_zero() {
        assert!(counts(&json!({"error": "unauthorized"})).is_err());
    }

    #[test]
    fn only_new_waiting_chats_notify() {
        let one = Waiting {
            conversation_id: "a".to_owned(),
            title: "A".to_owned(),
        };
        let two = Waiting {
            conversation_id: "b".to_owned(),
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
