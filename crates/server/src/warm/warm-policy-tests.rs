use std::time::{Duration, Instant};

use zenro_contract::acp_agent::AcpAgentId;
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
        images: Vec::new(),
        model: Some("opus".into()),
        native_session_id: NativeSessionId("s".into()),
        resume: true,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: Some("medium".into()),
        },
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
    }
}

fn entry(fingerprint: WarmFingerprint) -> WarmEntry {
    WarmEntry {
        fingerprint,
        parked_at: Instant::now(),
        generation: 1,
        process: None,
    }
}

fn parked(ages: &[u64], busy: &[bool]) -> (Vec<WarmCandidate>, Instant) {
    let now = Instant::now() + Duration::from_secs(100_000);
    let candidates = ages
        .iter()
        .zip(busy.iter().chain(std::iter::repeat(&false)))
        .enumerate()
        .map(|(generation, (age, busy))| WarmCandidate {
            conversation_id: ConversationId::new_v7(),
            generation: generation as u64,
            busy: *busy,
            last_seen: now - Duration::from_secs(*age),
        })
        .collect();

    (candidates, now)
}

fn victims(candidates: &[WarmCandidate], picked: &[usize]) -> Vec<Victim> {
    picked
        .iter()
        .map(|at| (candidates[*at].conversation_id, candidates[*at].generation))
        .collect()
}

fn settings(enabled: bool, cap: WarmCap) -> WarmChatsSettings {
    WarmChatsSettings { enabled, cap }
}

#[test]
fn over_the_cap_the_least_recently_used_chats_go_first() {
    let (three, _) = parked(&[30, 10, 20], &[]);

    assert_eq!(
        over_cap(&three, settings(true, WarmCap::Two)),
        victims(&three, &[0])
    );

    let (seven, _) = parked(&[1, 2, 3, 4, 5, 6, 7], &[]);

    assert_eq!(
        over_cap(&seven, settings(true, WarmCap::Five)),
        victims(&seven, &[6, 5])
    );
}

#[test]
fn over_the_cap_an_idle_chat_goes_before_an_older_busy_one() {
    let (candidates, _) = parked(&[50, 10, 20], &[true]);

    assert_eq!(
        over_cap(&candidates, settings(true, WarmCap::Two)),
        victims(&candidates, &[2])
    );
}

#[test]
fn no_cap_keeps_every_chat_and_off_ends_all_but_background_work() {
    let (candidates, _) = parked(&[3, 2, 1], &[false, true]);

    assert!(over_cap(&candidates, settings(true, WarmCap::Unlimited)).is_empty());
    assert_eq!(
        over_cap(&candidates, settings(false, WarmCap::Unlimited)),
        victims(&candidates, &[0, 2])
    );
}

#[test]
fn only_chats_idle_for_the_whole_timeout_are_reaped() {
    let idle = IDLE_TIMEOUT.as_secs();
    let (candidates, now) = parked(&[idle + 1, idle - 1], &[]);

    assert_eq!(idle_past(&candidates, now), victims(&candidates, &[0]));
}

#[test]
fn background_work_pins_a_chat_past_the_idle_timeout_but_not_the_pin() {
    let idle = IDLE_TIMEOUT.as_secs();
    let pin = BUSY_PIN.as_secs();
    let (candidates, now) = parked(&[idle + 1, pin + 1], &[true, true]);

    assert_eq!(idle_past(&candidates, now), victims(&candidates, &[1]));
}

#[test]
fn a_launch_setting_change_never_reuses_the_agent() {
    let base = request();
    let fingerprint = WarmFingerprint::of(Harness::Claude, &base);
    let warm = entry(fingerprint.clone());
    let mut cwd = base.clone();
    let mut permission = base.clone();
    let mut plan = base.clone();

    cwd.cwd = "/elsewhere".into();
    permission.controls.permission_mode = PermissionMode::FullAccess;
    plan.controls.plan = PlanMode::On;

    assert!(can_reuse(Some(&warm), &fingerprint, false));
    assert!(!can_reuse(None, &fingerprint, true));

    for changed in [cwd, permission, plan] {
        let next = WarmFingerprint::of(Harness::Claude, &changed);

        assert!(!can_reuse(Some(&warm), &next, true), "{changed:?}");
    }
}

#[test]
fn another_acp_agent_or_a_fresh_session_never_reuses_the_agent() {
    let mut base = request();

    base.spawn.acp_agent = AcpAgentId::parse("hermes").ok();

    let warm = entry(WarmFingerprint::of(Harness::Acp, &base));
    let mut other_agent = base.clone();
    let mut fresh = base.clone();

    other_agent.spawn.acp_agent = AcpAgentId::parse("gemini").ok();
    fresh.native_session_id = NativeSessionId("another".into());

    for changed in [other_agent, fresh] {
        let next = WarmFingerprint::of(Harness::Acp, &changed);

        assert!(!can_reuse(Some(&warm), &next, true), "{changed:?}");
    }
}

#[test]
fn a_model_or_effort_change_reuses_only_an_agent_that_applies_it_live() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut model = base.clone();
    let mut effort = base.clone();

    model.model = Some("sonnet".into());
    effort.controls.effort = Some("high".into());

    for changed in [model, effort] {
        let next = WarmFingerprint::of(Harness::Claude, &changed);

        assert!(can_reuse(Some(&warm), &next, true), "{changed:?}");
        assert!(!can_reuse(Some(&warm), &next, false), "{changed:?}");
    }
}

#[test]
fn clearing_the_model_or_effort_needs_a_fresh_agent_even_live() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut model = base.clone();
    let mut effort = base.clone();

    model.model = None;
    effort.controls.effort = None;

    for changed in [model, effort] {
        let next = WarmFingerprint::of(Harness::Claude, &changed);

        assert!(!can_reuse(Some(&warm), &next, true), "{changed:?}");
    }
}

#[test]
fn a_new_prompt_with_the_same_settings_reuses_the_agent() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut next = base;

    next.text = "and then".into();
    next.run_id = RunId::new_v7();

    assert!(can_reuse(
        Some(&warm),
        &WarmFingerprint::of(Harness::Claude, &next),
        false
    ));
}
