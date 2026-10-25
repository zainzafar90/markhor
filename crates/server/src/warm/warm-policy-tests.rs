use std::time::{Duration, Instant};

use zenro_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use zenro_contract::chat_settings::Subagents;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, NativeSessionId, RunId};
use zenro_contract::warm::{WarmCap, WarmChatsSettings};

use super::*;

fn request() -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: "/work".into(),
        text: "hi".into(),
        model: Some("opus".into()),
        native_session_id: NativeSessionId("s".into()),
        resume: true,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
        },
        keep_warm: true,
    }
}

fn entry(fingerprint: WarmFingerprint, parked_at: Instant) -> WarmEntry {
    WarmEntry {
        fingerprint,
        parked_at,
    }
}

fn parked(ages: &[u64]) -> (WarmEntries, Vec<ConversationId>, Instant) {
    let now = Instant::now() + Duration::from_secs(10_000);
    let fingerprint = WarmFingerprint::of(Harness::Claude, &request());
    let ids: Vec<ConversationId> = ages.iter().map(|_| ConversationId::new_v7()).collect();
    let entries = ids
        .iter()
        .zip(ages)
        .map(|(id, age)| {
            let at = now - Duration::from_secs(*age);

            (*id, entry(fingerprint.clone(), at))
        })
        .collect();

    (entries, ids, now)
}

fn settings(enabled: bool, cap: WarmCap) -> WarmChatsSettings {
    WarmChatsSettings { enabled, cap }
}

#[test]
fn over_the_cap_the_least_recently_used_chats_go_first() {
    let (entries, ids, _) = parked(&[30, 10, 20]);

    assert_eq!(
        over_cap(&entries, settings(true, WarmCap::Two)),
        vec![ids[0]]
    );

    let mut five = parked(&[1, 2, 3, 4, 5, 6, 7]);
    let evicted = over_cap(&five.0, settings(true, WarmCap::Five));

    five.1.reverse();
    assert_eq!(evicted, five.1[..2].to_vec());
}

#[test]
fn no_cap_keeps_every_chat_and_off_ends_them_all() {
    let (entries, ids, _) = parked(&[3, 2, 1]);

    assert!(over_cap(&entries, settings(true, WarmCap::Unlimited)).is_empty());
    assert_eq!(over_cap(&entries, settings(false, WarmCap::Unlimited)), ids);
}

#[test]
fn only_chats_idle_for_the_whole_timeout_are_reaped() {
    let idle = IDLE_TIMEOUT.as_secs();
    let (entries, ids, now) = parked(&[idle + 1, idle - 1]);

    assert_eq!(idle_past(&entries, now, IDLE_TIMEOUT), vec![ids[0]]);
}

#[test]
fn a_model_effort_permission_or_plan_change_never_reuses_the_agent() {
    let base = request();
    let fingerprint = WarmFingerprint::of(Harness::Claude, &base);
    let warm = entry(fingerprint.clone(), Instant::now());
    let mut model = base.clone();
    let mut effort = base.clone();
    let mut permission = base.clone();
    let mut plan = base.clone();

    model.model = Some("sonnet".into());
    effort.controls.effort = Some("high".into());
    permission.controls.permission_mode = PermissionMode::FullAccess;
    plan.controls.plan = PlanMode::On;

    assert!(can_reuse(Some(&warm), &fingerprint));
    assert!(!can_reuse(None, &fingerprint));

    for changed in [model, effort, permission, plan] {
        let next = WarmFingerprint::of(Harness::Claude, &changed);

        assert!(!can_reuse(Some(&warm), &next), "{changed:?}");
    }
}

#[test]
fn a_new_prompt_with_the_same_settings_reuses_the_agent() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base), Instant::now());
    let mut next = base;

    next.text = "and then".into();
    next.run_id = RunId::new_v7();

    assert!(can_reuse(
        Some(&warm),
        &WarmFingerprint::of(Harness::Claude, &next)
    ));
}
