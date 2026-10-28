use super::*;

#[test]
fn a_moves_own_steps_never_forward_so_a_user_device_cannot_lock_through_the_hub() {
    let id = "01920000-0000-7000-8000-000000000001";

    for rest in [
        format!("transfers/{id}/target/begin"),
        format!("transfers/{id}/target/commit"),
        format!("transfers/{id}/source/{id}/lock"),
        format!("transfers/{id}/source/{id}/unlock"),
        format!("transfers/{id}/source/{id}/finish"),
        format!("transfers/{id}/source-file/patch"),
        format!("transfers/{id}/target-file/patch"),
        format!("transfers/{id}/target/publish"),
        "transfers/target-plan".to_owned(),
    ] {
        assert_eq!(forward_rule(&rest), None, "{rest}");
    }
}

#[test]
fn the_moves_user_facing_routes_still_forward() {
    let id = "01920000-0000-7000-8000-000000000001";

    for rest in [
        "transfers".to_owned(),
        "transfers/preview".to_owned(),
        format!("transfers/{id}"),
        format!("transfers/{id}/resolve"),
        format!("transfers/{id}/cancel"),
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
