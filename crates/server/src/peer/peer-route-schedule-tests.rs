use super::*;

#[test]
fn schedule_routes_forward_so_the_hub_manages_each_machines_schedules() {
    let id = "01920000-0000-7000-8000-000000000001";

    for rest in [
        "schedule/tasks".to_owned(),
        format!("schedule/tasks/{id}"),
        format!("schedule/tasks/{id}/runs"),
        format!("schedule/tasks/{id}/run-now"),
    ] {
        assert_eq!(
            forward_rule(&rest),
            Some(Forward::Call(CALL_DEADLINE)),
            "{rest}"
        );
    }
}
