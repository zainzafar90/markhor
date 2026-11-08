use markhor_contract::agent_input_limits::MAX_HELD_REQUESTS;

use super::refuse_overflow;
use crate::agent_process::Carry;

fn ask(id: usize) -> String {
    format!(
        r#"{{"type":"control_request","request_id":"r{id}","request":{{"subtype":"can_use_tool","tool_name":"Bash","input":{{}}}}}}"#
    )
}

#[test]
fn held_asks_past_the_limit_are_denied_and_earlier_ones_kept() {
    let mut carry = Carry {
        held: (0..MAX_HELD_REQUESTS - 1).map(ask).collect(),
        ..Carry::default()
    };

    assert_eq!(refuse_overflow(&carry, &ask(1000)), None);

    carry.held.push(ask(MAX_HELD_REQUESTS));

    let denial = refuse_overflow(&carry, &ask(9999)).expect("a denial");

    assert!(denial.contains("r9999") && denial.contains("deny"));
    assert_eq!(carry.held.len(), MAX_HELD_REQUESTS);
    assert_eq!(refuse_overflow(&carry, r#"{"type":"result"}"#), None);
}
