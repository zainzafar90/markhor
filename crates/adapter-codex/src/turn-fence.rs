use serde_json::Value;

use crate::wire::text_at;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Pass,
    /* ours is unknown yet: wait for it */
    Hold,
    /* an earlier turn's late output */
    Drop,
}

/* match our thread's notifications to this turn */
pub fn gate(thread: Option<&str>, ours: Option<&str>, method: &str, params: &Value) -> Gate {
    let from = text_at(params, "/threadId");

    if thread.is_some_and(|thread| !from.is_empty() && from != thread) {
        return Gate::Pass;
    }

    let theirs = match text_at(params, "/turnId") {
        "" => text_at(params, "/turn/id"),
        id => id,
    };

    match (ours, theirs) {
        (_, "") => Gate::Pass,
        (Some(ours), theirs) if ours == theirs => Gate::Pass,
        (Some(_), _) => Gate::Drop,
        (None, _) if method == "turn/started" => Gate::Pass,
        (None, _) => Gate::Hold,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn notifications_pass_only_for_this_turn_and_wait_until_it_is_known() {
        let item = json!({ "turnId": "t2", "delta": "x" });
        let ended = json!({ "turn": { "id": "t1" } });
        let limits = json!({ "rateLimits": {} });

        assert_eq!(
            gate(None, Some("t2"), "item/agentMessage/delta", &item),
            Gate::Pass
        );

        assert_eq!(gate(None, Some("t2"), "turn/completed", &ended), Gate::Drop);

        assert_eq!(
            gate(None, None, "item/agentMessage/delta", &item),
            Gate::Hold
        );

        assert_eq!(gate(None, None, "turn/started", &ended), Gate::Pass);

        assert_eq!(
            gate(
                Some("a"),
                Some("t2"),
                "turn/completed",
                &json!({ "threadId": "b" })
            ),
            Gate::Pass,
            "another thread is the normalizer's to note"
        );

        assert_eq!(
            gate(None, Some("t2"), "account/rateLimits/updated", &limits),
            Gate::Pass
        );
    }
}
