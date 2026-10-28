use super::*;
use zenro_contract::agent_controls::{PermissionMode, PlanMode};
use zenro_contract::handoff::ControlSet;
use zenro_contract::harness::Harness;

use crate::handoff::pending::StoredPending;

pub(super) fn key(harness: Harness) -> AgentKey {
    AgentKey {
        harness,
        acp_agent: None,
        account: None,
    }
}

pub(super) fn chat_on(harness: Harness, mode: PermissionMode, plan: PlanMode) -> ChatAgent {
    ChatAgent {
        key: key(harness),
        model: "opus".to_owned(),
        controls: ControlSet {
            permission_mode: mode,
            plan,
            effort: "high".to_owned(),
        },
        native: NativeSessionId("n0".to_owned()),
        resume: Some(NativeSessionId("r0".to_owned())),
        pending: None,
    }
}

pub(super) fn pick(harness: Harness, fresh: bool) -> Pick {
    Pick {
        target: key(harness),
        model: None,
        effort: None,
        fresh,
    }
}

pub(super) fn input<'a>(
    chat: &'a ChatAgent,
    pick: &'a Pick,
    entry: Option<SessionEntry>,
) -> PlanInput<'a> {
    PlanInput {
        chat,
        pick,
        entry,
        has_history: true,
        new_session: NativeSessionId("new".to_owned()),
    }
}

pub(super) fn entry(stale: bool) -> SessionEntry {
    SessionEntry {
        native_session_id: NativeSessionId("theirs".to_owned()),
        last_ordinal: 4,
        stale,
    }
}

pub(super) fn switched(plan: Plan) -> AgentSwitched {
    match plan {
        Plan::Switch(switched) => *switched,
        Plan::Unchanged => panic!("expected a switch"),
    }
}

#[test]
fn a_new_agent_starts_a_fresh_session_and_remembers_where_it_came_from() {
    let chat = chat_on(Harness::Claude, PermissionMode::Auto, PlanMode::On);
    let pick = pick(Harness::Codex, false);
    let done = switched(plan_switch(&input(&chat, &pick, None)).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(done.session.resume_session_id, None);
    assert_eq!(done.session.native_session_id.0, "new");
    assert_eq!(pending.from.harness, Harness::Claude);
    assert_eq!(pending.kind, SwitchKind::Switched);
    assert!(!pending.resumes);
    assert_eq!(done.controls.permission_mode, PermissionMode::Ask);
}

#[test]
fn an_agent_that_ran_here_before_resumes_its_own_session() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Codex, false);
    let done = switched(plan_switch(&input(&chat, &pick, Some(entry(false)))).unwrap());

    assert_eq!(done.session.resume_session_id.unwrap().0, "theirs");
    assert!(done.pending.unwrap().resumes);
}

#[test]
fn a_stale_session_is_not_resumed_and_the_divider_says_started_fresh() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Codex, false);
    let done = switched(plan_switch(&input(&chat, &pick, Some(entry(true)))).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(done.session.resume_session_id, None);
    assert_eq!(pending.kind, SwitchKind::StartedFresh);
    assert!(!pending.resumes);
}

#[test]
fn the_same_agent_fresh_session_never_resumes_even_with_an_entry() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Claude, true);
    let done = switched(plan_switch(&input(&chat, &pick, Some(entry(false)))).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(done.session.resume_session_id, None);
    assert_eq!(pending.kind, SwitchKind::Fresh);
    assert_eq!(done.agent.model, "opus");
}

#[test]
fn picking_the_agent_the_last_turn_ran_on_undoes_the_pick_and_the_mode_change() {
    let mut chat = chat_on(Harness::Claude, PermissionMode::Auto, PlanMode::On);
    let first = pick(Harness::Codex, false);
    let away = switched(plan_switch(&input(&chat, &first, None)).unwrap());

    chat.key = key(Harness::Codex);
    chat.controls = away.controls.clone();
    chat.pending = away.pending.map(StoredPending::new);

    let back = pick(Harness::Claude, false);
    let done = switched(plan_switch(&input(&chat, &back, Some(entry(false)))).unwrap());

    assert_eq!(done.pending, None);
    assert_eq!(done.agent.harness, Harness::Claude);
    assert_eq!(done.agent.model, "opus");
    assert_eq!(done.controls.permission_mode, PermissionMode::Auto);
    assert_eq!(done.controls.plan, PlanMode::On);
    assert_eq!(done.session.resume_session_id.unwrap().0, "theirs");
}

#[test]
fn a_fresh_pick_of_the_agent_the_pending_switch_left_never_resumes_its_session() {
    let mut chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let away = switched(plan_switch(&input(&chat, &pick(Harness::Codex, false), None)).unwrap());

    chat.key = key(Harness::Codex);
    chat.pending = away.pending.map(StoredPending::new);

    let back = pick(Harness::Claude, true);
    let done = switched(plan_switch(&input(&chat, &back, Some(entry(false)))).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(done.session.resume_session_id, None);
    assert_eq!(pending.kind, SwitchKind::Fresh);
    assert!(!pending.resumes);
}

#[test]
fn picking_a_second_agent_keeps_the_original_baseline_for_the_undo() {
    let mut chat = chat_on(Harness::Claude, PermissionMode::Auto, PlanMode::Off);
    let first = pick(Harness::Codex, false);
    let away = switched(plan_switch(&input(&chat, &first, None)).unwrap());

    chat.key = key(Harness::Codex);
    chat.pending = away.pending.map(StoredPending::new);

    let second = pick(Harness::Opencode, false);
    let done = switched(plan_switch(&input(&chat, &second, None)).unwrap());
    let pending = done.pending.unwrap();

    assert_eq!(pending.from.harness, Harness::Claude);
    assert_eq!(pending.from_controls.permission_mode, PermissionMode::Auto);
    assert_eq!(
        done.controls.permission_mode,
        PermissionMode::AutoAcceptEdits
    );
}

#[test]
fn a_chat_with_no_turns_just_changes_agent_without_a_hand_over() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Codex, false);
    let mut empty = input(&chat, &pick, None);

    empty.has_history = false;

    let done = switched(plan_switch(&empty).unwrap());

    assert_eq!(done.pending, None);
    assert_eq!(done.agent.harness, Harness::Codex);
}

#[test]
fn picking_the_current_agent_again_is_refused_not_a_silent_change() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Claude, false);

    assert!(plan_switch(&input(&chat, &pick, None)).is_err());
}

#[test]
fn an_agent_that_cannot_hold_the_picked_mode_refuses_the_switch() {
    let chat = chat_on(Harness::Claude, PermissionMode::Ask, PlanMode::Off);
    let pick = pick(Harness::Pi, false);

    assert!(plan_switch(&input(&chat, &pick, None)).is_err());
}
