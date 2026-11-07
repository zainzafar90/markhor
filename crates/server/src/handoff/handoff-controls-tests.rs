use super::*;
use markhor_contract::harness::Harness;

fn set(mode: PermissionMode, plan: PlanMode, effort: &str) -> ControlSet {
    ControlSet {
        permission_mode: mode,
        plan,
        effort: effort.to_owned(),
    }
}

fn key(harness: Harness) -> AgentKey {
    AgentKey {
        harness,
        acp_agent: None,
        account: None,
    }
}

#[test]
fn plan_on_a_target_without_plan_becomes_ask_and_says_so() {
    let from = set(PermissionMode::Auto, PlanMode::On, "high");
    let carried = carry(&from, &key(Harness::Acp), None, true).unwrap();

    assert_eq!(carried.controls.permission_mode, PermissionMode::Ask);
    assert_eq!(carried.controls.plan, PlanMode::Off);
    assert!(
        carried
            .note
            .as_deref()
            .unwrap()
            .starts_with("Ask (no plan mode on ")
    );
}

#[test]
fn a_mode_the_target_lacks_steps_down_never_up() {
    let from = set(PermissionMode::Auto, PlanMode::Off, "default");
    let carried = carry(&from, &key(Harness::Opencode), None, true).unwrap();

    assert_eq!(
        carried.controls.permission_mode,
        PermissionMode::AutoAcceptEdits
    );
    assert_eq!(
        carried.note.as_deref(),
        Some("Auto-accept edits (no Auto mode on OpenCode)")
    );
}

#[test]
fn a_supported_mode_and_plan_carry_over_without_a_note() {
    let from = set(PermissionMode::Auto, PlanMode::On, "default");
    let carried = carry(&from, &key(Harness::Claude), None, true).unwrap();

    assert_eq!(carried.controls, from);
    assert_eq!(carried.note, None);
}

#[test]
fn full_access_only_agents_refuse_a_safer_pick_instead_of_stepping_up() {
    let from = set(PermissionMode::Ask, PlanMode::Off, "default");

    assert!(carry(&from, &key(Harness::Pi), None, true).is_err());

    let free = set(PermissionMode::FullAccess, PlanMode::Off, "default");

    assert!(carry(&free, &key(Harness::Pi), None, true).is_ok());
}

#[test]
fn plan_on_a_full_access_only_agent_is_refused() {
    let from = set(PermissionMode::FullAccess, PlanMode::On, "default");

    assert!(carry(&from, &key(Harness::Pi), None, true).is_err());
}

#[test]
fn another_agent_gets_its_default_effort_unless_one_is_asked_for() {
    let from = set(PermissionMode::Ask, PlanMode::Off, "xhigh");
    let other = carry(&from, &key(Harness::Codex), None, true).unwrap();
    let asked = carry(&from, &key(Harness::Codex), Some("high"), true).unwrap();
    let same = carry(&from, &key(Harness::Claude), None, false).unwrap();

    assert_eq!(other.controls.effort, "default");
    assert_eq!(asked.controls.effort, "high");
    assert_eq!(same.controls.effort, "xhigh");
}
