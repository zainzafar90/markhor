use super::*;

#[test]
fn transfer_routes_forward_under_one_prefix_with_a_long_budget_for_the_slow_steps() {
    let id = "01920000-0000-7000-8000-000000000001";

    for rest in [
        format!("transfers/{id}/target/begin"),
        format!("transfers/{id}/target/commit"),
        format!("transfers/{id}/source/{id}/lock"),
        "transfers/target-plan".to_owned(),
    ] {
        assert_eq!(
            forward_rule(&rest),
            Some(Forward::Call(TRANSFER_DEADLINE)),
            "{rest}"
        );
    }

    for rest in [
        format!("transfers/{id}"),
        format!("transfers/{id}/target/status"),
        format!("transfers/{id}/source-file/patch"),
    ] {
        assert_eq!(
            forward_rule(&rest),
            Some(Forward::Call(CALL_DEADLINE)),
            "{rest}"
        );
    }
}

#[test]
fn a_transfer_path_cannot_climb_out_of_its_prefix() {
    for rest in [
        "transfers/../browse",
        "transfers/%2e%2e/browse",
        "transfers//target/begin",
        "transfers/x/target/../../../projects/open",
    ] {
        assert_eq!(forward_rule(rest), None, "{rest}");
    }
}
