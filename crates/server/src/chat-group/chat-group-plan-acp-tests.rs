use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_group::{GroupPlacement, GroupTarget};
use markhor_contract::harness::Harness;

use super::plan_group;
use super::rig::{group, target};

fn acp_target(agent: &str) -> GroupTarget {
    let mut acp = target(Harness::Acp, None);

    acp.acp_agent = Some(AcpAgentId::parse(agent).unwrap());

    acp
}

#[test]
fn an_acp_target_carries_its_agent_and_is_labelled_by_it() {
    let targets = vec![acp_target("hermes"), target(Harness::Codex, None)];
    let plan = plan_group(&group(GroupPlacement::Worktree, targets)).unwrap();

    assert_eq!(plan.targets[0].label, "hermes");
    assert_eq!(
        plan.targets[0].target.acp_agent,
        acp_target("hermes").acp_agent
    );
}

#[test]
fn two_different_acp_agents_do_not_share_a_label() {
    let targets = vec![acp_target("hermes"), acp_target("gemini")];
    let plan = plan_group(&group(GroupPlacement::Worktree, targets)).unwrap();

    assert_eq!(plan.targets[0].label, "hermes");
    assert_eq!(plan.targets[1].label, "gemini");
}

#[test]
fn an_acp_target_needs_an_agent_and_an_agent_needs_acp() {
    let bare = vec![target(Harness::Acp, None), target(Harness::Codex, None)];
    let mut stray = vec![target(Harness::Claude, None), target(Harness::Codex, None)];

    stray[1].acp_agent = acp_target("hermes").acp_agent;

    for targets in [bare, stray] {
        assert!(plan_group(&group(GroupPlacement::Worktree, targets)).is_err());
    }
}
