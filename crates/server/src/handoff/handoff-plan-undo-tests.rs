use super::*;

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
