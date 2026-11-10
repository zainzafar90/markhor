use super::*;

fn values(model: &str, mode: PermissionMode) -> SettingValues {
    SettingValues {
        subagents: Subagents::On,
        default_model: model.to_owned(),
        permission_mode: mode,
        plan: PlanMode::Off,
        effort: "default".to_owned(),
        agent_options: AgentOptions::default(),
    }
}

#[test]
fn a_stale_change_to_another_field_does_not_lose_the_newer_one() {
    let then = values("default", PermissionMode::Ask);
    let current = values("opus", PermissionMode::Ask);
    let next = values("opus", PermissionMode::FullAccess);

    assert!(!conflicting(&then, &current, &next));
}

#[test]
fn a_stale_change_to_the_same_field_conflicts() {
    let then = values("default", PermissionMode::Ask);
    let current = values("opus", PermissionMode::Ask);
    let next = values("sonnet", PermissionMode::Ask);

    assert!(conflicting(&then, &current, &next));
}
