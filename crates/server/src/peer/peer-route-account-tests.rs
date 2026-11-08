use super::*;

#[test]
fn account_routes_forward_so_the_hub_manages_each_machines_accounts() {
    let id = "01920000-0000-7000-8000-000000000001";

    for rest in [
        "accounts".to_owned(),
        format!("accounts/{id}"),
        format!("accounts/{id}/remove"),
    ] {
        assert_eq!(
            forward_rule(&rest),
            Some(Forward::Call(CALL_DEADLINE)),
            "{rest}"
        );
    }
}
