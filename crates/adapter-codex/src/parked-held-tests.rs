use markhor_contract::agent_input_limits::MAX_HELD_REQUESTS;

use super::refuse_overflow;

fn ask(id: usize) -> String {
    format!(
        r#"{{"id":{id},"method":"item/commandExecution/requestApproval","params":{{"itemId":"i{id}"}}}}"#
    )
}

#[test]
fn held_requests_past_the_limit_are_refused_and_earlier_ones_kept() {
    let mut held: Vec<String> = (0..MAX_HELD_REQUESTS - 1).map(ask).collect();

    assert_eq!(refuse_overflow(&held, &ask(1000)), None);

    held.push(ask(MAX_HELD_REQUESTS));

    let refusal = refuse_overflow(&held, &ask(9999)).expect("a refusal");

    assert!(refusal.contains("9999") && refusal.contains("error"));
    assert_eq!(held.len(), MAX_HELD_REQUESTS);
    assert_eq!(
        refuse_overflow(&held, r#"{"method":"turn/completed","params":{}}"#),
        None
    );
}
