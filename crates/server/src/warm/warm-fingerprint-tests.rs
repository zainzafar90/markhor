use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::NativeSessionId;

use super::tests::{entry, request};
use super::*;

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
fn another_harness_never_reuses_a_parked_agent_even_with_identical_settings() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));

    for other in [Harness::Codex, Harness::Opencode, Harness::Pi, Harness::Acp] {
        let next = WarmFingerprint::of(other, &base);

        assert!(!can_reuse(Some(&warm), &next, true), "{other:?}");
        assert!(!can_reuse(Some(&warm), &next, false), "{other:?}");
    }
}

#[test]
fn an_agent_option_change_needs_a_fresh_agent_even_live() {
    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut fast = base.clone();

    fast.controls.options.fast_mode = Some(true);

    let next = WarmFingerprint::of(Harness::Claude, &fast);

    assert!(!can_reuse(Some(&warm), &next, true));
}

#[test]
fn a_model_change_with_stored_options_needs_a_fresh_agent() {
    let mut base = request();

    base.model = Some("sonnet".to_owned());
    base.controls.options.fast_mode = Some(true);

    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut other_model = base.clone();

    other_model.model = Some("opus".to_owned());

    let next = WarmFingerprint::of(Harness::Claude, &other_model);

    assert!(!can_reuse(Some(&warm), &next, true));

    base.controls.options = Default::default();
    other_model.controls.options = Default::default();

    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let next = WarmFingerprint::of(Harness::Claude, &other_model);

    assert!(can_reuse(Some(&warm), &next, true));
}

#[test]
fn a_changed_or_removed_project_env_needs_a_fresh_agent() {
    use markhor_contract::project_env::ProjectEnv;

    let pair = |value: &str| vec![("TOKEN".to_owned(), value.to_owned())];
    let mut base = request();

    base.spawn.env = ProjectEnv::new(pair("s3cret-old"), vec!["s3cret-old".into()]);

    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut rotated = base.clone();
    let mut removed = base.clone();

    rotated.spawn.env = ProjectEnv::new(pair("s3cret-new"), vec!["s3cret-new".into()]);
    removed.spawn.env = ProjectEnv::default();

    assert!(can_reuse(
        Some(&warm),
        &WarmFingerprint::of(Harness::Claude, &base),
        true
    ));

    for changed in [rotated, removed] {
        let next = WarmFingerprint::of(Harness::Claude, &changed);

        assert!(!can_reuse(Some(&warm), &next, true));
        assert!(!format!("{next:?}").contains("s3cret"));
    }
}
