#![allow(clippy::unwrap_used)]

use markhor_contract::acp_agent::AcpAgentId;

use super::*;

fn hermes_spec() -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse("hermes").unwrap(),
        ..spec("hermes")
    }
}

fn spec(command: &str) -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse("agent").unwrap(),
        label: "Agent".to_owned(),
        command: command.into(),
        args: Vec::new(),
        env_allow: Vec::new(),
    }
}

fn modes(current: &str, available: &[&str]) -> Modes {
    Modes {
        current: Some(current.to_owned()),
        available: available.iter().map(|id| (*id).to_owned()).collect(),
    }
}

fn hermes(ceiling: PermissionMode, current: &str) -> ModePlan {
    let offered = modes(current, &["default", "accept_edits", "dont_ask"]);

    mode_plan(
        (&hermes_spec(), Some("hermes-agent")),
        ceiling,
        Some(&offered),
    )
}

#[test]
fn full_access_runs_any_agent_as_it_is() {
    assert_eq!(
        mode_plan((&spec("gemini"), None), PermissionMode::FullAccess, None),
        ModePlan::Free
    );
}

#[test]
fn hermes_modes_come_from_its_own_source() {
    assert_eq!(
        hermes(PermissionMode::Ask, "default"),
        ModePlan::Hold("default".to_owned())
    );
    assert_eq!(
        hermes(PermissionMode::Ask, "dont_ask"),
        ModePlan::Switch("default".to_owned())
    );
    assert_eq!(
        hermes(PermissionMode::AutoAcceptEdits, "default"),
        ModePlan::Switch("accept_edits".to_owned())
    );
}

#[test]
fn an_agent_nobody_verified_is_refused_below_full_access_whatever_it_reports() {
    let offered = modes("default", &["default", "ask", "plan"]);

    for ceiling in [
        PermissionMode::Ask,
        PermissionMode::AutoAcceptEdits,
        PermissionMode::Auto,
    ] {
        assert!(matches!(
            mode_plan((&spec("gemini"), None), ceiling, Some(&offered)),
            ModePlan::Refuse(_)
        ));
        assert!(matches!(
            mode_plan((&spec("gemini"), None), ceiling, None),
            ModePlan::Refuse(_)
        ));
    }
}

#[test]
fn a_verified_agent_that_does_not_offer_its_mode_or_reports_none_is_refused() {
    let without = modes("x", &["other"]);
    let hermes_spec = hermes_spec();

    assert!(matches!(
        mode_plan(
            (&hermes_spec, Some("hermes-agent")),
            PermissionMode::Ask,
            Some(&without)
        ),
        ModePlan::Refuse(_)
    ));
    assert!(matches!(
        mode_plan(
            (&hermes_spec, Some("hermes-agent")),
            PermissionMode::Ask,
            None
        ),
        ModePlan::Refuse(_)
    ));
    assert!(matches!(
        hermes(PermissionMode::Auto, "default"),
        ModePlan::Refuse(_)
    ));
}

#[test]
fn the_preset_id_and_the_agents_own_name_must_both_say_hermes() {
    let offered = modes("dont_ask", &["default", "accept_edits", "dont_ask"]);

    for who in [
        (&hermes_spec(), None),
        (&hermes_spec(), Some("some-other-agent")),
        (&spec("hermes"), Some("hermes-agent")),
    ] {
        assert!(
            matches!(
                mode_plan(who, PermissionMode::Ask, Some(&offered)),
                ModePlan::Refuse(_)
            ),
            "{who:?}"
        );
    }
}
