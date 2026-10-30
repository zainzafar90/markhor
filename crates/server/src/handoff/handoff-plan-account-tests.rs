use super::tests::{chat_on, entry, input, key, pick, switched};
use super::*;
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;

fn work() -> AccountId {
    AccountId(uuid::Uuid::parse_str("01920000-0000-7000-8000-00000000a001").unwrap())
}

fn on_work(harness: Harness) -> Pick {
    Pick {
        target: AgentKey {
            account: Some(work()),
            ..key(harness)
        },
        model: None,
        effort: None,
        fresh: false,
    }
}

#[test]
fn another_account_of_the_same_agent_keeps_the_model_and_is_a_switch_not_a_fresh_start() {
    let chat = chat_on(Harness::Claude, PermissionMode::Auto, PlanMode::On);
    let pick = on_work(Harness::Claude);
    let done = switched(plan_switch(&input(&chat, &pick, None)).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(done.agent.model, "opus");
    assert_eq!(done.agent.account, Some(work()));
    assert_eq!(pending.kind, SwitchKind::Switched);
    assert!(!pending.resumes);
    assert_eq!(done.controls.permission_mode, PermissionMode::Auto);
    assert_eq!(done.controls.plan, PlanMode::On);
    assert_eq!(done.session.resume_session_id, None);
}

#[test]
fn picking_an_account_on_a_chat_with_no_turns_keeps_the_model_and_leaves_no_divider() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = on_work(Harness::Claude);
    let mut empty = input(&chat, &pick, None);

    empty.has_history = false;

    let done = switched(plan_switch(&empty).unwrap());

    assert_eq!(done.agent.model, "opus");
    assert_eq!(done.agent.account, Some(work()));
    assert!(done.pending.is_none());
}

#[test]
fn an_agent_that_ran_here_on_another_account_resumes_that_accounts_session() {
    let mut chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);

    chat.key.account = Some(work());

    let pick = pick(Harness::Claude, false);
    let done = switched(plan_switch(&input(&chat, &pick, Some(entry(false)))).unwrap());

    assert_eq!(done.agent.account, None);
    assert_eq!(done.session.resume_session_id.unwrap().0, "theirs");
    assert!(done.pending.unwrap().resumes);
}
