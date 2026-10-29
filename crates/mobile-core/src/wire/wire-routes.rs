use url::form_urlencoded::Serializer;
use zenro_contract::ids::ConversationId;

/* one chat's route; ids are typed, so nothing needs escaping */
pub fn chat_path(id: ConversationId, tail: &str) -> String {
    format!("/v1/conversations/{id}/{tail}")
}

/* "?a=b" for the set entries, "" when none are */
pub fn query_string(entries: &[(&str, Option<String>)]) -> String {
    let mut query = Serializer::new(String::new());

    for (name, value) in entries {
        if let Some(value) = value {
            query.append_pair(name, value);
        }
    }

    let text = query.finish();

    if text.is_empty() {
        return text;
    }

    format!("?{text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_route_carries_the_id_and_tail() {
        let id = ConversationId::new_v7();

        assert_eq!(
            chat_path(id, "blocks"),
            format!("/v1/conversations/{id}/blocks")
        );
    }

    #[test]
    fn a_query_keeps_set_entries_and_escapes_them() {
        let query = query_string(&[
            ("limit", Some("100".into())),
            ("before", None),
            ("q", Some("a b&c".into())),
        ]);

        assert_eq!(query, "?limit=100&q=a+b%26c");
        assert_eq!(query_string(&[("before", None)]), "");
    }
}
